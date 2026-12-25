declare const text: string, anything: any, el: HTMLElement, root: ShadowRoot, node: Node;
declare const mixed: HTMLElement | { innerHTML: string }, maybe: HTMLElement | null;
declare function run(): void;

const div = document.createElement("div");
div.innerHTML = "plain";
div.innerHTML = "<b>bold</b>";
div.innerHTML = text;
el.innerHTML = "";
el.innerHTML = text;
el["innerHTML"] = text;
el.innerHTML += text;
root.innerHTML = text;
mixed.innerHTML = text;
maybe!.innerHTML = text;
anything.innerHTML = text;
const fake = { innerHTML: "", replaceSync(s: string) {}, src: "", write(s: string) {} };
fake.innerHTML = text;
fake.replaceSync(text);
fake.src = text;
fake.write(text);

el.insertAdjacentHTML("beforeend", text);
document.write(text);
new DOMParser().parseFromString(text, "text/html");
document.execCommand("copy");
document.execCommand("insertHTML", false, text);

el.setAttribute("class", text);
el.setAttribute("onclick", text);
el.setAttribute(text, text);
el.setAttributeNS(null, "href", text);

eval(text);
new Function(text);
setTimeout(run, 10);
setTimeout(() => run(), 10);
setTimeout("run()", 10);
setTimeout(text, 10);
setTimeout(anything, 10);
new Worker(text);

const script = document.createElement("script"), style = document.createElement("style");
script.src = text;
script.text = text;
script.textContent = text;
style.textContent = text;
style.append(text);
div.textContent = text;
node.textContent = text;
div.append(text);
new Image().src = text;

const sheet = new CSSStyleSheet();
sheet.replaceSync(text);
sheet.replace(text);
sheet.insertRule(text);
text.replace("a", "b");
document.adoptedStyleSheets = [sheet];

window.open(text);
open(text);
location.href = text;
location.assign(text);
window.location.replace(text);
document.location = text;
(document.createElement("a")).href = text;

function shadowed(eval_: string, open: (s: string) => void, location: { href: string }) {
  open(text);
  location.href = text;
}
htmlSafeByReview(text, { justification: "" });
declare function htmlSafeByReview(s: string, o: object): void;

declare const optional: string | null, form: HTMLFormElement, frame: HTMLIFrameElement;
const kept = (el.innerHTML = text);
el.innerHTML = optional!;
el.outerHTML = optional as any;
open(text, "_blank", "noopener");
open(new URL(text));
location = text as any;
form.action = text; /* keep */ frame.srcdoc = `<p>${text}</p>`;
location.assign(/* why */ text);
location.replace(open(text) ? "a" : text);
function framed(window: { open(s: string): void }) {
  window.open(text);
  open(text);
}
declare global { interface TrustedHTML { toJSON(): string } }
declare const vouched: TrustedHTML | string;
el.innerHTML = vouched as string;
declare function importScripts(...urls: string[]): void;
const load = importScripts.bind(self);
self.importScripts.call(self, text);
eval.apply(null, [text]);
run.bind(null);
function own(importScripts: () => void) { importScripts.bind(null); }
export {};

declare const approved: TrustedHTML;
document.write(approved);
document.write(approved, text);
document.write(text, approved);
eval(approved);
window.open(text, approved);
el.insertAdjacentHTML("beforeend", approved);
script.innerHTML = text;
style.innerHTML = text;

// Each source form should report once, including calls with type arguments.
el["innerHTML"] ||= text;
el?.insertAdjacentHTML("beforeend", text);
el.insertAdjacentHTML?.("beforeend", text);
el?.["insertAdjacentHTML"]?.("beforeend", text);
document["write"](text);
eval?.(text);
window["eval"](text);
document.write<string>(text);
new Worker<string>(text);
document.write(...[text]);
declare const key: string;
el[key] = text;
