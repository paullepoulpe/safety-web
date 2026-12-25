//! Browser security policy over native tsqr sites.
use crate::safevalues::{Setter, setters, suggest};
use std::sync::Arc;
use tsqr::*;
mod safevalues;

/// One or more names that share receivers and guidance.
struct Rule {
    patterns: fn(&str) -> Vec<String>,
    names: &'static [&'static str],
    /// Receiver types. Empty means a global function or class.
    targets: &'static [&'static str],
    group: &'static str,
    help: &'static str,
    /// The names are ordinary methods and properties elsewhere, such as
    /// `replace`. They need type evidence, or a receiver like `document`.
    common: bool,
}

const ELEMENTS: &[&str] = &["Element", "ShadowRoot"];
pub(crate) const CONTENT: &[&str] = &[
    "HTMLScriptElement",
    "SVGScriptElement",
    "HTMLStyleElement",
    "SVGStyleElement",
];

macro_rules! rules {
    ($($op:ident $names:expr, $targets:expr, $group:literal, $common:literal, $help:literal;)*) => {
        &[$(Rule { patterns: $op, names: &$names, targets: $targets, group: $group, help: $help, common: $common }),*]
    };
}

static RULES: &[Rule] = rules! {
    writes ["innerHTML"], ELEMENTS, "html", false, "Use textContent for plain text, or sanitize intended markup with safevalues.";
    writes ["outerHTML"], &["Element"], "html", false, "Replace the node explicitly, or use setElementOuterHtml with SafeHtml.";
    writes ["srcdoc"], &["HTMLIFrameElement"], "html", false, "Use setIframeSrcdoc with SafeHtml and review sandboxing.";
    calls ["insertAdjacentHTML"], &["Element"], "html", false, "Use elementInsertAdjacentHtml with SafeHtml, or insert text.";
    calls ["write", "writeln"], &["Document"], "html", true, "Build DOM nodes instead of writing into the document stream.";
    calls ["parseFromString"], &["DOMParser"], "html", false, "Review the MIME type and parse trusted input only.";
    calls ["createContextualFragment"], &["Range"], "html", false, "Review the parsing context and sanitize the markup.";
    calls ["parseHTMLUnsafe"], &["Document"], "html", false, "Review the parser options and consider Document.parseHTML.";
    calls ["setHTMLUnsafe", "appendHTMLUnsafe", "prependHTMLUnsafe", "streamHTMLUnsafe", "streamAppendHTMLUnsafe", "streamPrependHTMLUnsafe"], ELEMENTS, "html", false, "Use the method without the Unsafe suffix.";
    calls ["beforeHTMLUnsafe", "afterHTMLUnsafe", "replaceWithHTMLUnsafe", "streamBeforeHTMLUnsafe", "streamAfterHTMLUnsafe", "streamReplaceWithHTMLUnsafe"], &["Element", "CharacterData"], "html", false, "Use the method without the Unsafe suffix and review the parent.";
    calls ["execCommand"], &["Document"], "html", false, "Replace HTML insertion with explicit DOM operations.";
    calls ["setAttribute", "setAttributeNS"], &["Element"], "attribute", false, "Use a dedicated setter for this sensitive attribute.";
    calls ["eval", "Function"], &[], "code", false, "Remove dynamic compilation. Use a parser or a fixed dispatch table.";
    constructors ["Function"], &[], "code", false, "Replace runtime compilation with a function.";
    calls ["setInterval", "setTimeout"], &[], "code", false, "Pass a callback instead of source text.";
    constructors ["Worker", "SharedWorker"], &[], "worker", false, "Load the worker from a trusted resource URL.";
    calls ["importScripts"], &[], "worker", false, "Restrict imports to reviewed worker resources.";
    calls ["register"], &["ServiceWorkerContainer"], "worker", true, "Restrict the service worker origin and scope.";
    calls ["createPolicy"], &["TrustedTypePolicyFactory"], "policy", false, "Review the policy and restrict who can create one.";
    writes ["src"], &["HTMLScriptElement", "HTMLIFrameElement", "HTMLEmbedElement"], "resource", true, "Restrict the origin and use a trusted resource URL.";
    writes ["data"], &["HTMLObjectElement"], "resource", true, "Use a trusted resource URL for embedded content.";
    writes ["text"], &["HTMLScriptElement"], "content", true, "Avoid dynamic script text. Use a reviewed script builder.";
    writes ["textContent", "innerText"], CONTENT, "content", true, "Use a reviewed script or stylesheet builder.";
    calls ["appendChild", "append", "prepend", "replaceChildren", "insertBefore", "replaceChild"], CONTENT, "content", true, "Review text inserted into a script or stylesheet.";
    calls ["replaceSync"], &["CSSStyleSheet"], "css", false, "Build the stylesheet with safeStyleSheet.";
    calls ["replace"], &["CSSStyleSheet"], "css", true, "Build the stylesheet with safeStyleSheet.";
    calls ["navigate"], &["Navigation"], "navigation", true, "Check the URL scheme and allowed origins.";
    calls ["assign", "replace"], &["Location"], "navigation", true, "Check the URL scheme and allowed origins.";
    calls ["open"], &["Window"], "navigation", true, "Check the destination and opener policy.";
    writes ["href"], &["Location", "HTMLAnchorElement", "HTMLAreaElement", "HTMLBaseElement"], "navigation", true, "Check the URL scheme and allowed origins.";
    writes ["action"], &["HTMLFormElement"], "navigation", true, "Restrict the form destination.";
    writes ["formAction"], &["HTMLButtonElement", "HTMLInputElement"], "navigation", false, "Restrict the form destination.";
    writes ["location"], &["Window", "Document"], "navigation", true, "Check the URL scheme and allowed origins.";
    calls ["htmlSafeByReview", "scriptSafeByReview", "resourceUrlSafeByReview", "styleSheetSafeByReview", "trustedResourceUrlSafeByReview"], &[], "conversion", false, "Replace the review escape with a safe builder.";
};

/// The type of receivers that need no checker in browser code.
fn well_known(text: &str) -> &'static str {
    match text {
        "document" | "window.document" => "Document",
        "location" | "window.location" | "document.location" => "Location",
        "window" | "globalThis" | "self" | "top" | "parent" => "Window",
        "navigation" | "window.navigation" => "Navigation",
        "navigator.serviceWorker" => "ServiceWorkerContainer",
        _ => "",
    }
}

const URL_ATTRIBUTES: &[&str] = &[
    "src",
    "srcdoc",
    "href",
    "xlink:href",
    "action",
    "formaction",
    "data",
];

// Optional access and optional calls are independent.
fn calls(name: &str) -> Vec<String> {
    let mut patterns = Vec::new();
    for callee in [
        name.to_owned(),
        format!("$receiver.{name}"),
        format!(r#"$receiver["{name}"]"#),
        format!("$receiver?.{name}"),
        format!(r#"$receiver?.["{name}"]"#),
    ] {
        patterns.push(format!("{callee}($$$args)"));
        patterns.push(format!("{callee}?.($$$args)"));
    }
    patterns
}

fn constructors(name: &str) -> Vec<String> {
    vec![
        format!("new {name}($$$args)"),
        format!("new $receiver.{name}($$$args)"),
        format!(r#"new $receiver["{name}"]($$$args)"#),
    ]
}

fn writes(name: &str) -> Vec<String> {
    let mut patterns = Vec::new();
    for op in "= += -= *= **= /= %= <<= >>= >>>= &= ^= |= &&= ||= ??=".split_whitespace() {
        patterns.push(format!("$receiver.{name} {op} $value"));
        patterns.push(format!(r#"$receiver["{name}"] {op} $value"#));
        if name == "location" {
            patterns.push(format!("location {op} $value"));
        }
    }
    patterns
}

/// Registers every rule.
pub fn engine<H: Host>() -> Engine<H> {
    let mut engine = Engine::default();
    let setters = Arc::new(setters());
    for rule in RULES {
        for &name in rule.names {
            let mut registration = engine.rule(format!("{}.{name}", rule.group));
            for source in (rule.patterns)(name) {
                let setters = setters.clone();
                registration.on(
                    Pattern::new(&source).unwrap().including_type_arguments(),
                    move |m| rule.check(name, &setters, m),
                );
            }
            if matches!(name, "eval" | "importScripts") {
                for method in ["bind", "call", "apply"] {
                    for source in calls(method) {
                        registration.on(
                            Pattern::new(&source).unwrap().including_type_arguments(),
                            move |m| passed_on(m, name, rule.help),
                        );
                    }
                }
            }
        }
    }
    engine
}

/// Reports `importScripts.bind(self)` and the like, which hand the function to
/// code that no other rule sees.
fn passed_on<H: Host>(m: &mut Match<'_, '_, H>, expected: &str, help: &'static str) {
    let Some(receiver) = m.site.receiver else {
        return;
    };
    let (name, object) = match H::view(receiver) {
        View::Ident(name) => (name, None),
        View::Member { object, name, .. } => (name, Some(object)),
        _ => return,
    };
    if name != expected {
        return;
    }
    let evidence = match object {
        None => m.global(receiver),
        Some(o) if well_known(m.text(o)) == "Window" && !shadowed(m, o) => Evidence::Unknown,
        Some(_) => return,
    };
    if evidence == Evidence::Unrelated {
        return;
    }
    let confidence = if evidence == Evidence::Typed {
        "typed"
    } else {
        "possible"
    };
    m.report(help).confidence = confidence;
}

impl Rule {
    fn check<H: Host>(&self, name: &str, setters: &[Setter<H>], m: &mut Match<'_, '_, H>) {
        if !relevant(name, m) {
            return;
        }
        if matches!(name, "setTimeout" | "setInterval") {
            match source_text(m) {
                Evidence::Unrelated => return,
                Evidence::Unknown => {
                    if self.receiver(m) != Evidence::Unrelated {
                        m.skip();
                    }
                    return;
                }
                _ => {}
            }
        }
        let evidence = self.receiver(m);
        if evidence == Evidence::Unrelated {
            return;
        }
        if self.common && evidence < Evidence::Partial {
            return m.skip();
        }
        if trusted(m) {
            return;
        }
        let typed = evidence == Evidence::Typed;
        let mut fix = vec![];
        let mut suggestions = vec![];
        let mut withheld = None;
        let mut plain = false;
        if name == "innerHTML" && m.site.simple && !m.site.computed {
            plain = render_text(m, &mut fix, &mut suggestions);
        }
        if typed && !plain {
            match suggest(setters, m) {
                Ok(s) => suggestions.extend(s),
                Err(reason) => withheld = Some(reason),
            }
        }
        let confidence = if typed { "typed" } else { "possible" };
        let finding = m.report(self.help);
        finding.confidence = confidence;
        finding.fix = fix;
        finding.suggestions = suggestions;
        finding.withheld = withheld;
    }

    fn receiver<H: Host>(&self, m: &mut Match<'_, '_, H>) -> Evidence {
        if self.group == "conversion" {
            return Evidence::Unknown;
        }
        let Some(receiver) = m.site.receiver else {
            if !self.targets.is_empty() && !self.targets.contains(&"Window") {
                return Evidence::Unrelated;
            }
            return m.global(m.site.key.unwrap());
        };
        let text = m.text(receiver);
        if m.site.name == "parseHTMLUnsafe" {
            // A static method on the constructor.
            return match text {
                "Document" => m.global(receiver),
                _ => Evidence::Unrelated,
            };
        }
        let mut known = well_known(text);
        if !known.is_empty() && shadowed(m, receiver) {
            known = "";
        }
        if self.targets.is_empty() {
            return match known {
                "Window" => Evidence::Unknown,
                _ => Evidence::Unrelated,
            };
        }
        match m.relation(receiver, self.targets) {
            Evidence::Unknown if self.targets.contains(&known) => Evidence::Partial,
            evidence => evidence,
        }
    }
}

/// Checks the arguments that make an operation safe by themselves.
fn relevant<H: Host>(name: &str, m: &Match<'_, '_, H>) -> bool {
    let args = &m.site.args;
    let text = |i: usize| args.get(i).and_then(|&n| literal::<H>(n));
    match name {
        "eval" | "importScripts" | "createPolicy" | "setTimeout" | "setInterval" => {
            !args.is_empty()
        }
        "open" => !args.is_empty() && text(0) != Some(""),
        "execCommand" => {
            !args.is_empty() && text(0).is_none_or(|t| t.eq_ignore_ascii_case("insertHTML"))
        }
        "setAttribute" | "setAttributeNS" => {
            let i = usize::from(name == "setAttributeNS");
            let sensitive = |t: &str| {
                let key = t.to_lowercase();
                key.starts_with("on") || URL_ATTRIBUTES.contains(&key.as_str())
            };
            i < args.len() && text(i).is_none_or(sensitive)
        }
        _ => true,
    }
}

/// Whether a path such as `window.document` starts at a name the file declares
/// or imports.
fn shadowed<'a, H: Host>(m: &mut Match<'_, 'a, H>, mut node: H::Node<'a>) -> bool {
    while let View::Member { object, .. } = H::view(node) {
        node = object;
    }
    m.binding(node) != Binding::Free
}

/// Decides whether a timer argument is a string of code.
fn source_text<H: Host>(m: &mut Match<'_, '_, H>) -> Evidence {
    let node = m.site.args[0];
    match H::view(node) {
        View::Function { .. } => Evidence::Unrelated,
        View::Str(_) => Evidence::Typed,
        _ if m.text(node).starts_with('`') && m.text(node).ends_with('`') => Evidence::Typed,
        _ => m.stringy(node),
    }
}

/// Only the appropriate type on the payload can vouch for a sink.
fn trusted<H: Host>(m: &mut Match<'_, '_, H>) -> bool {
    if m.site.op == Op::Write && !m.site.simple {
        return false;
    }
    let name = m.site.name;
    let (kind, index, all) = match name {
        "innerHTML"
        | "outerHTML"
        | "srcdoc"
        | "parseFromString"
        | "createContextualFragment"
        | "parseHTMLUnsafe"
        | "setHTMLUnsafe"
        | "appendHTMLUnsafe"
        | "prependHTMLUnsafe"
        | "beforeHTMLUnsafe"
        | "afterHTMLUnsafe"
        | "replaceWithHTMLUnsafe" => ("TrustedHTML", 0, false),
        "insertAdjacentHTML" => ("TrustedHTML", 1, false),
        "execCommand" => ("TrustedHTML", 2, false),
        "write" | "writeln" => ("TrustedHTML", 0, true),
        "eval" | "setTimeout" | "setInterval" | "text" => ("TrustedScript", 0, false),
        "src"
            if m.site
                .receiver
                .is_some_and(|r| m.relation(r, &["HTMLScriptElement"]) == Evidence::Typed) =>
        {
            ("TrustedScriptURL", 0, false)
        }
        "Worker" | "SharedWorker" | "register" | "importScripts" => {
            ("TrustedScriptURL", 0, m.site.name == "importScripts")
        }
        _ => return false,
    };
    let len = m.site.args.len();
    let end = if all { len } else { index + 1 };
    index < len && (index..end).all(|i| m.relation(m.site.args[i], &[kind]) == Evidence::Typed)
}

/// Offers textContent. It is automatic only for a typed div and text without
/// markup, character references or newlines the parser rewrites. Returns whether
/// the text is plain, so that nothing else is worth offering.
fn render_text<H: Host>(
    m: &mut Match<'_, '_, H>,
    fix: &mut Vec<Edit>,
    suggestions: &mut Vec<Suggestion>,
) -> bool {
    let receiver = m.site.receiver.unwrap();
    if m.relation(receiver, &["HTMLElement"]) != Evidence::Typed
        || m.relation(receiver, CONTENT) >= Evidence::Partial
    {
        return false;
    }
    let plain = literal::<H>(m.site.args[0]).is_some_and(|t| !t.contains(['<', '&', '\r', '\0']));
    let edits = m.rename("textContent");
    if plain && m.relation(receiver, &["HTMLDivElement"]) == Evidence::Typed {
        *fix = edits;
        return true;
    }
    let title = match plain {
        true => "set textContent",
        false => "set textContent, which shows markup literally",
    };
    suggestions.push(Suggestion {
        title: title.into(),
        preferred: false,
        edits,
    });
    plain
}
