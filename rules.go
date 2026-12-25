// Package safetyweb applies browser security policy to native tsqr sites.
package safetyweb

import (
	"slices"
	"strings"

	"github.com/microsoft/TypeScript/tsc/shim/ast"
	"github.com/microsoft/TypeScript/tsc/shim/ast/host"
	q "github.com/paullepoulpe/tsqr"
)

// A rule covers one or more names that share receivers and guidance.
type rule struct {
	patterns func(string) []string
	names    string
	// targets are the receiver types. Empty means a global function or class.
	targets string
	group   string
	help    string
	// common marks names that are ordinary methods and properties elsewhere,
	// such as replace. They need type evidence, or a receiver like `document`.
	common bool
}

const (
	elements = "Element ShadowRoot"
	content  = "HTMLScriptElement SVGScriptElement HTMLStyleElement SVGStyleElement"
)

var rules = []rule{
	{writes, "innerHTML", elements, "html", "Use textContent for plain text, or sanitize intended markup with safevalues.", false},
	{writes, "outerHTML", "Element", "html", "Replace the node explicitly, or use setElementOuterHtml with SafeHtml.", false},
	{writes, "srcdoc", "HTMLIFrameElement", "html", "Use setIframeSrcdoc with SafeHtml and review sandboxing.", false},
	{calls, "insertAdjacentHTML", "Element", "html", "Use elementInsertAdjacentHtml with SafeHtml, or insert text.", false},
	{calls, "write writeln", "Document", "html", "Build DOM nodes instead of writing into the document stream.", true},
	{calls, "parseFromString", "DOMParser", "html", "Review the MIME type and parse trusted input only.", false},
	{calls, "createContextualFragment", "Range", "html", "Review the parsing context and sanitize the markup.", false},
	{calls, "parseHTMLUnsafe", "Document", "html", "Review the parser options and consider Document.parseHTML.", false},
	{calls, "setHTMLUnsafe appendHTMLUnsafe prependHTMLUnsafe streamHTMLUnsafe streamAppendHTMLUnsafe streamPrependHTMLUnsafe", elements, "html", "Use the method without the Unsafe suffix.", false},
	{calls, "beforeHTMLUnsafe afterHTMLUnsafe replaceWithHTMLUnsafe streamBeforeHTMLUnsafe streamAfterHTMLUnsafe streamReplaceWithHTMLUnsafe", "Element CharacterData", "html", "Use the method without the Unsafe suffix and review the parent.", false},
	{calls, "execCommand", "Document", "html", "Replace HTML insertion with explicit DOM operations.", false},
	{calls, "setAttribute setAttributeNS", "Element", "attribute", "Use a dedicated setter for this sensitive attribute.", false},
	{calls, "eval Function", "", "code", "Remove dynamic compilation. Use a parser or a fixed dispatch table.", false},
	{constructors, "Function", "", "code", "Replace runtime compilation with a function.", false},
	{calls, "setInterval setTimeout", "", "code", "Pass a callback instead of source text.", false},
	{constructors, "Worker SharedWorker", "", "worker", "Load the worker from a trusted resource URL.", false},
	{calls, "importScripts", "", "worker", "Restrict imports to reviewed worker resources.", false},
	{calls, "register", "ServiceWorkerContainer", "worker", "Restrict the service worker origin and scope.", true},
	{calls, "createPolicy", "TrustedTypePolicyFactory", "policy", "Review the policy and restrict who can create one.", false},
	{writes, "src", "HTMLScriptElement HTMLIFrameElement HTMLEmbedElement", "resource", "Restrict the origin and use a trusted resource URL.", true},
	{writes, "data", "HTMLObjectElement", "resource", "Use a trusted resource URL for embedded content.", true},
	{writes, "text", "HTMLScriptElement", "content", "Avoid dynamic script text. Use a reviewed script builder.", true},
	{writes, "textContent innerText", content, "content", "Use a reviewed script or stylesheet builder.", true},
	{calls, "appendChild append prepend replaceChildren insertBefore replaceChild", content, "content", "Review text inserted into a script or stylesheet.", true},
	{calls, "replaceSync", "CSSStyleSheet", "css", "Build the stylesheet with safeStyleSheet.", false},
	{calls, "replace", "CSSStyleSheet", "css", "Build the stylesheet with safeStyleSheet.", true},
	{calls, "navigate", "Navigation", "navigation", "Check the URL scheme and allowed origins.", true},
	{calls, "assign replace", "Location", "navigation", "Check the URL scheme and allowed origins.", true},
	{calls, "open", "Window", "navigation", "Check the destination and opener policy.", true},
	{writes, "href", "Location HTMLAnchorElement HTMLAreaElement HTMLBaseElement", "navigation", "Check the URL scheme and allowed origins.", true},
	{writes, "action", "HTMLFormElement", "navigation", "Restrict the form destination.", true},
	{writes, "formAction", "HTMLButtonElement HTMLInputElement", "navigation", "Restrict the form destination.", false},
	{writes, "location", "Window Document", "navigation", "Check the URL scheme and allowed origins.", true},
	{calls, "htmlSafeByReview scriptSafeByReview resourceUrlSafeByReview styleSheetSafeByReview trustedResourceUrlSafeByReview", "", "conversion", "Replace the review escape with a safe builder.", false},
}

// wellKnown types the receivers that need no checker in browser code.
var wellKnown = map[string]string{
	"document": "Document", "window.document": "Document",
	"location": "Location", "window.location": "Location", "document.location": "Location",
	"window": "Window", "globalThis": "Window", "self": "Window", "top": "Window", "parent": "Window",
	"navigation": "Navigation", "window.navigation": "Navigation",
	"navigator.serviceWorker": "ServiceWorkerContainer",
}

var urlAttributes = strings.Fields("src srcdoc href xlink:href action formaction data")

// Each spelling is a separate pattern. Optional access and optional calls
// are independent: obj?.method(), obj.method?.() and obj?.method?.().
func calls(name string) []string {
	var patterns []string
	for _, callee := range []string{
		name, "$receiver." + name, `$receiver["` + name + `"]`, "$receiver?." + name, `$receiver?.["` + name + `"]`,
	} {
		patterns = append(patterns, callee+"($$$args)", callee+"?.($$$args)")
	}
	return patterns
}

func constructors(name string) []string {
	return []string{"new " + name + "($$$args)", "new $receiver." + name + "($$$args)", `new $receiver["` + name + `"]($$$args)`}
}

func writes(name string) []string {
	var patterns []string
	for _, op := range strings.Fields("= += -= *= **= /= %= <<= >>= >>>= &= ^= |= &&= ||= ??=") {
		patterns = append(patterns, "$receiver."+name+" "+op+" $value", `$receiver["`+name+`"] `+op+" $value")
		if name == "location" {
			patterns = append(patterns, "location "+op+" $value")
		}
	}
	return patterns
}

// Engine registers every rule.
func Engine() *q.Engine {
	e := new(q.Engine)
	for _, r := range rules {
		for _, name := range strings.Fields(r.names) {
			registration := e.Rule(r.group + "." + name)
			for _, source := range r.patterns(name) {
				registration.On(q.Pattern(source).IncludingTypeArguments(), func(m *q.Match) { r.check(name, m) })
			}
			if name == "eval" || name == "importScripts" {
				for _, method := range []string{"bind", "call", "apply"} {
					for _, source := range calls(method) {
						registration.On(q.Pattern(source).IncludingTypeArguments(), func(m *q.Match) { passedOn(m, name, r.help) })
					}
				}
			}
		}
	}
	return e
}

// passedOn reports importScripts.bind(self) and the like, which hand the
// function to code that no other rule sees.
func passedOn(m *q.Match, name, help string) {
	n := m.Receiver
	if n == nil {
		return
	}
	evidence := host.Unknown
	if n.Kind == ast.KindPropertyAccessExpression {
		object := n.Expression()
		if wellKnown[m.Text(object)] != "Window" || shadowed(m, object) {
			return
		}
		n = n.Name()
	} else if n.Kind != ast.KindIdentifier {
		return
	}
	if n.Text() != name {
		return
	}
	if n == m.Receiver {
		if evidence = m.Global(n); evidence == host.Unrelated {
			return
		}
	}
	confidence := "possible"
	if evidence == host.Typed {
		confidence = "typed"
	}
	m.Report(help).Confidence = confidence
}

func (r *rule) check(name string, m *q.Match) {
	if !r.relevant(name, m) {
		return
	}
	if name == "setTimeout" || name == "setInterval" {
		switch sourceText(m, m.Args[0]) {
		case host.Unrelated:
			return
		case host.Unknown:
			if r.receiver(m) != host.Unrelated {
				m.Skip()
			}
			return
		}
	}
	evidence := r.receiver(m)
	switch {
	case evidence == host.Unrelated:
		return
	case r.common && evidence < host.Partial:
		m.Skip()
		return
	}
	if trusted(m) {
		return
	}
	confidence := "possible"
	if evidence == host.Typed {
		confidence = "typed"
	}
	f := m.Report(r.help)
	f.Confidence = confidence
	if name == "innerHTML" && m.Simple && !m.Computed && renderText(m, f) {
		return
	}
	if evidence == host.Typed {
		suggest(m, f)
	}
}

// relevant checks the arguments that make an operation safe by themselves.
func (r *rule) relevant(name string, m *q.Match) bool {
	switch name {
	case "eval", "importScripts", "createPolicy", "setTimeout", "setInterval":
		return len(m.Args) > 0
	case "open":
		return len(m.Args) > 0 && !(q.Literal(m.Args[0]) && m.Args[0].Text() == "")
	case "execCommand":
		return len(m.Args) > 0 && !(q.Literal(m.Args[0]) && !strings.EqualFold(m.Args[0].Text(), "insertHTML"))
	case "setAttribute", "setAttributeNS":
		i := 0
		if name == "setAttributeNS" {
			i = 1
		}
		if i >= len(m.Args) {
			return false
		}
		if a := m.Args[i]; q.Literal(a) {
			key := strings.ToLower(a.Text())
			return strings.HasPrefix(key, "on") || slices.Contains(urlAttributes, key)
		}
	}
	return true
}

func (r *rule) receiver(m *q.Match) host.Evidence {
	if r.group == "conversion" {
		return host.Unknown
	}
	text := ""
	if m.Receiver != nil {
		text = m.Text(m.Receiver)
	}
	targets := strings.Fields(r.targets)
	known := wellKnown[text]
	if m.Name == "parseHTMLUnsafe" { // a static method on the constructor
		if text != "Document" {
			return host.Unrelated
		}
		return m.Global(m.Receiver)
	}
	if m.Receiver == nil {
		if len(targets) > 0 && !slices.Contains(targets, "Window") {
			return host.Unrelated
		}
		return m.Global(m.Key)
	}
	if known != "" && shadowed(m, m.Receiver) {
		known = ""
	}
	if len(targets) == 0 {
		if known != "Window" {
			return host.Unrelated
		}
		return host.Unknown
	}
	evidence := host.Relation(m.Checker, m.Receiver, targets...)
	if evidence == host.Unknown && slices.Contains(targets, known) {
		return host.Partial
	}
	return evidence
}

// shadowed reports whether a path such as window.document starts at a name
// the file declares or imports.
func shadowed(m *q.Match, n *ast.Node) bool {
	for n.Kind == ast.KindPropertyAccessExpression {
		n = n.Expression()
	}
	return m.Binding(n).Origin != host.Free
}

// sourceText decides whether a timer argument is a string of code.
func sourceText(m *q.Match, n *ast.Node) host.Evidence {
	switch n.Kind {
	case ast.KindFunctionExpression, ast.KindArrowFunction:
		return host.Unrelated
	case ast.KindStringLiteral, ast.KindNoSubstitutionTemplateLiteral, ast.KindTemplateExpression:
		return host.Typed
	}
	return host.Stringy(m.Checker, n)
}

// Only the type appropriate to the sink can vouch for its input. Options,
// positions and other arguments say nothing about the payload.
func trusted(m *q.Match) bool {
	if m.Checker == nil || m.Op == q.Write && !m.Simple {
		return false
	}
	values := m.Args
	if m.Value != nil {
		values = []*ast.Node{m.Value}
	}
	kind, index, all := "TrustedHTML", 0, false
	switch m.Name {
	case "innerHTML", "outerHTML", "srcdoc", "parseFromString", "createContextualFragment",
		"parseHTMLUnsafe", "setHTMLUnsafe", "appendHTMLUnsafe", "prependHTMLUnsafe",
		"beforeHTMLUnsafe", "afterHTMLUnsafe", "replaceWithHTMLUnsafe":
	case "insertAdjacentHTML":
		index = 1
	case "execCommand":
		index = 2
	case "write", "writeln":
		all = true
	case "eval", "setTimeout", "setInterval", "text":
		kind = "TrustedScript"
	case "src":
		if host.Relation(m.Checker, m.Receiver, "HTMLScriptElement") != host.Typed {
			return false
		}
		kind = "TrustedScriptURL"
	case "Worker", "SharedWorker", "register", "importScripts":
		kind, all = "TrustedScriptURL", m.Name == "importScripts"
	default:
		return false
	}
	if index >= len(values) {
		return false
	}
	if !all {
		values = values[index : index+1]
	}
	for _, n := range values {
		if host.Relation(m.Checker, n, kind) != host.Typed {
			return false
		}
	}
	return true
}

// renderText offers textContent. It is automatic only for a typed div and
// text without markup, character references or newlines the parser rewrites.
// It reports whether the text is plain, so that nothing else is worth offering.
func renderText(m *q.Match, f *q.Finding) bool {
	if host.Relation(m.Checker, m.Receiver, "HTMLElement") != host.Typed ||
		host.Relation(m.Checker, m.Receiver, strings.Fields(content)...) >= host.Partial {
		return false
	}
	plain := q.Literal(m.Value) && !strings.ContainsAny(m.Value.Text(), "<&\r\x00")
	if plain && host.Relation(m.Checker, m.Receiver, "HTMLDivElement") == host.Typed {
		f.Fix = m.Rename("textContent")
		return true
	}
	title := "set textContent"
	if !plain {
		title = "set textContent, which shows markup literally"
	}
	f.Suggestions = append(f.Suggestions, q.Suggestion{Title: title, Edits: m.Rename("textContent")})
	return plain
}
