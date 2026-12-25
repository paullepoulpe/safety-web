//! Suggests SafeValues counterparts for safety-web findings.
use crate::CONTENT;
use tsqr::*;

/// Replaces one write or call with its SafeValues counterpart.
pub(crate) struct Setter<H: Host> {
    pattern: Pattern<H>,
    template: Template,
    /// The types the function accepts for the first argument.
    receivers: &'static [&'static str],
    title: String,
    html: bool,
}

fn html<H: Host>(
    receivers: &'static [&'static str],
    pattern: &str,
    function: &str,
    args: &str,
) -> Setter<H> {
    let template = Template::new(&format!("{function}({args}, sanitizeHtml($html))"))
        .unwrap()
        .import(&[
            Module("safevalues/dom").export(function),
            Module("safevalues").export("sanitizeHtml"),
        ])
        .unwrap();
    Setter {
        pattern: Pattern::new(pattern).unwrap(),
        template,
        receivers,
        title: format!("use SafeValues {function} with sanitized markup"),
        html: true,
    }
}

fn url<H: Host>(
    receivers: &'static [&'static str],
    pattern: &str,
    function: &str,
    args: &str,
) -> Setter<H> {
    let template = Template::new(&format!("{function}({args})"))
        .unwrap()
        .import(&[Module("safevalues/dom").export(function)])
        .unwrap();
    Setter {
        pattern: Pattern::new(pattern).unwrap(),
        template,
        receivers,
        title: format!("use SafeValues {function}"),
        html: false,
    }
}

#[rustfmt::skip]
pub(crate) fn setters<H: Host>() -> Vec<Setter<H>> {
    vec![
        html(&["Element", "ShadowRoot"], "$el.innerHTML = $html", "setElementInnerHtml", "$el"),
        html(&["Element"], "$el.outerHTML = $html", "setElementOuterHtml", "$el"),
        html(&["Element"], "$el.insertAdjacentHTML($at, $html)", "elementInsertAdjacentHtml", "$el, $at"),
        html(&["HTMLIFrameElement"], "$el.srcdoc = $html", "setIframeSrcdoc", "$el"),
        html(&["Document"], "$doc.write($html)", "documentWrite", "$doc"),
        url(&["HTMLAnchorElement"], "$el.href = $url", "setAnchorHref", "$el, $url"),
        url(&["HTMLAreaElement"], "$el.href = $url", "setAreaHref", "$el, $url"),
        url(&["HTMLFormElement"], "$el.action = $url", "setFormAction", "$el, $url"),
        url(&["HTMLButtonElement"], "$el.formAction = $url", "setButtonFormaction", "$el, $url"),
        url(&["HTMLInputElement"], "$el.formAction = $url", "setInputFormaction", "$el, $url"),
        url(&["Location"], "$loc.href = $url", "setLocationHref", "$loc, $url"),
        url(&["Window", "Document"], "$owner.location = $url", "setLocationHref", "$owner.location, $url"),
        url(&[], "location = $url", "setLocationHref", "location, $url"),
        url(&["Location"], "$loc.assign($url)", "locationAssign", "$loc, $url"),
        url(&["Location"], "$loc.replace($url)", "locationReplace", "$loc, $url"),
        url(&["Window"], "$win.open($url, $$$rest)", "windowOpen", "$win, $url, $$$rest"),
        url(&[], "open($url, $$$rest)", "windowOpen", "window, $url, $$$rest"),
    ]
}

/// Finds the setter that fits. It needs review: the project must depend on
/// safevalues, and sanitizing can remove intended markup.
pub(crate) fn suggest<H: Host>(
    setters: &[Setter<H>],
    m: &mut Match<'_, '_, H>,
) -> Result<Option<Suggestion>, String> {
    let i = usize::from(m.site.name == "insertAdjacentHTML" && m.site.args.len() == 2);
    let Some(&value) = m.site.args.get(i) else {
        return Ok(None);
    };
    // The setters take strings, not URL objects or null.
    if !matches!(m.stringy(value), Evidence::Typed | Evidence::Unknown) {
        return Ok(None);
    }
    // A cast such as `trusted as string` hides markup that Trusted Types already
    // vouch for. Sanitizing it again could strip what the policy allowed.
    if m.relation(H::uncast(value), &["TrustedHTML"]) >= Evidence::Partial {
        return Ok(None);
    }
    for s in setters {
        if !s.pattern.matches(m) || m.site.op == Op::Write && m.consumed() {
            continue;
        }
        if let Some(receiver) = m.site.receiver {
            if m.relation(receiver, s.receivers) != Evidence::Typed {
                continue;
            }
            if s.html && m.relation(receiver, CONTENT) >= Evidence::Partial {
                return Ok(None); // SafeValues rejects scripts and styles
            }
        } else if m.site.name == "open" && m.lookup(m.site.key.unwrap(), "window") != Binding::Free
        {
            return Ok(None);
        }
        let edits = m.render(&s.template)?;
        return Ok(Some(Suggestion {
            title: s.title.clone(),
            preferred: true,
            edits,
        }));
    }
    Ok(None)
}
