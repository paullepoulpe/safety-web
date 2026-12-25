package safetyweb

import (
	"strings"

	"github.com/microsoft/TypeScript/tsc/shim/ast/host"
	q "github.com/paullepoulpe/tsqr"
)

// A setter replaces one write or call with its SafeValues counterpart.
type setter struct {
	pattern  q.CompiledPattern
	template q.CompiledTemplate
	// receiver is the type the function accepts for the first argument.
	receiver string
	title    string
	html     bool
}

func html(receiver, pattern, function, args string) setter {
	t := q.Template(function+"("+args+", sanitizeHtml($html))").
		Import(q.Module("safevalues/dom").Export(function), q.Module("safevalues").Export("sanitizeHtml"))
	return setter{q.Pattern(pattern), t, receiver, "use SafeValues " + function + " with sanitized markup", true}
}

func url(receiver, pattern, function, args string) setter {
	t := q.Template(function + "(" + args + ")").Import(q.Module("safevalues/dom").Export(function))
	return setter{q.Pattern(pattern), t, receiver, "use SafeValues " + function, false}
}

var setters = []setter{
	html("Element ShadowRoot", "$el.innerHTML = $html", "setElementInnerHtml", "$el"),
	html("Element", "$el.outerHTML = $html", "setElementOuterHtml", "$el"),
	html("Element", "$el.insertAdjacentHTML($at, $html)", "elementInsertAdjacentHtml", "$el, $at"),
	html("HTMLIFrameElement", "$el.srcdoc = $html", "setIframeSrcdoc", "$el"),
	html("Document", "$doc.write($html)", "documentWrite", "$doc"),
	url("HTMLAnchorElement", "$el.href = $url", "setAnchorHref", "$el, $url"),
	url("HTMLAreaElement", "$el.href = $url", "setAreaHref", "$el, $url"),
	url("HTMLFormElement", "$el.action = $url", "setFormAction", "$el, $url"),
	url("HTMLButtonElement", "$el.formAction = $url", "setButtonFormaction", "$el, $url"),
	url("HTMLInputElement", "$el.formAction = $url", "setInputFormaction", "$el, $url"),
	url("Location", "$loc.href = $url", "setLocationHref", "$loc, $url"),
	url("Window Document", "$owner.location = $url", "setLocationHref", "$owner.location, $url"),
	url("", "location = $url", "setLocationHref", "location, $url"),
	url("Location", "$loc.assign($url)", "locationAssign", "$loc, $url"),
	url("Location", "$loc.replace($url)", "locationReplace", "$loc, $url"),
	url("Window", "$win.open($url, $$$rest)", "windowOpen", "$win, $url, $$$rest"),
	url("", "open($url, $$$rest)", "windowOpen", "window, $url, $$$rest"),
}

// useSafeValues suggests the matching setter. It needs review: the project
// must depend on safevalues, and sanitizing can remove intended markup.
func useSafeValues(m *q.Match, f *q.Finding) {
	value := m.Value
	switch {
	case value != nil:
	case m.Name == "insertAdjacentHTML" && len(m.Args) == 2:
		value = m.Args[1]
	case len(m.Args) > 0:
		value = m.Args[0]
	default:
		return
	}
	// The setters take strings, not URL objects or null.
	if known := host.Stringy(m.Checker, value); known != host.Typed && known != host.Unknown {
		return
	}
	// A cast such as `trusted as string` hides markup that Trusted Types already
	// vouch for. Sanitizing it again could strip what the policy allowed.
	if host.Relation(m.Checker, host.Uncast(value), "TrustedHTML") >= host.Partial {
		return
	}
	for _, s := range setters {
		if !s.pattern.Match(m) || m.Op == q.Write && host.Consumed(m.Root) {
			continue
		}
		if m.Receiver != nil && host.Relation(m.Checker, m.Receiver, strings.Fields(s.receiver)...) != host.Typed {
			continue
		}
		if s.html && host.Relation(m.Checker, m.Receiver, strings.Fields(content)...) >= host.Partial {
			return // SafeValues rejects scripts and styles
		}
		if m.Name == "open" && m.Receiver == nil && m.Lookup(m.Key, "window").Origin != host.Free {
			return
		}
		edits, err := m.Render(s.template)
		if err != nil {
			f.Withheld = err.Error()
			return
		}
		f.Suggestions = append(f.Suggestions, q.Suggestion{Title: s.title, Preferred: true, Edits: edits})
		return
	}
}
