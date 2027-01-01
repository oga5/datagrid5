// Parse in inert template content. Never transfer source nodes or attributes.
function renderCellHtml(parent, source) {
  if (source.length > 16384) {
    parent.textContent = source;
    return;
  }
  const template = document.createElement("template");
  template.innerHTML = source;
  function append(target, root, depth) {
    if (depth > 16) {
      target.append(root.textContent);
      return;
    }
    for (const node of root.childNodes) {
      if (node.nodeType === Node.TEXT_NODE) {
        target.append(node.data);
        continue;
      }
      if (
        node.namespaceURI !== "http://www.w3.org/1999/xhtml" ||
        !["span", "font", "a", "strong", "b", "i", "em", "u"].includes(
          node.localName,
        )
      )
        continue;
      let tag = node.localName;
      let url;
      if (tag === "a") {
        const href = node.getAttribute("href") || "";
        if (/^https:\/\//i.test(href) && URL.canParse(href)) {
          const parsed = new URL(href);
          if (
            parsed.protocol === "https:" &&
            !parsed.username &&
            !parsed.password
          )
            url = parsed.href;
        }
        if (!url) tag = "span";
      }
      const el = document.createElement(tag === "font" ? "span" : tag);
      if (url) {
        el.href = url;
        el.target = "_blank";
        el.rel = "noopener noreferrer";
        el.style.pointerEvents = "auto";
        el.addEventListener("mousedown", (e) => e.stopPropagation());
        el.addEventListener("dblclick", (e) => e.stopPropagation());
      }
      const color =
        node.style.color || (tag === "font" && node.getAttribute("color"));
      if (
        color &&
        /^(?:#[a-f0-9]{3,8}|[a-z]+|rgba?\([0-9.,% /]+\))$/i.test(color) &&
        CSS.supports("color", color)
      )
        el.style.color = color;
      append(el, node, depth + 1);
      target.append(el);
    }
  }
  append(parent, template.content, 0);
}

function spreadsheetField(value) {
  if (/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i.test(value)) return value;
  return /^(?:[\t\r\n]|[\s\x00-\x1f\x7f]*[=+@＝＋－＠-])/.test(value)
    ? "'" + value
    : value;
}

// Only called on TSV serialized by Sheetflow. Preserve quotes and embedded line breaks.
function clipboardCodec() {
  let last;
  return {
    encode(raw) {
      const safe = raw.replace(/"(?:[^"]|"")*"|[^\t\r\n"]+/g, (field) => {
        if (!field.startsWith('"')) return spreadsheetField(field);
        return '"' + spreadsheetField(field.slice(1, -1)) + '"';
      });
      last = safe === raw ? null : { safe, raw };
      return safe;
    },
    decode(text) {
      if (text.length > 32 * 1024 * 1024)
        throw new RangeError("貼り付けサイズの上限は32 MiBです。");
      return last &&
        text.replaceAll("\r\n", "\n") === last.safe.replaceAll("\r\n", "\n")
        ? last.raw
        : text;
    },
  };
}
export { renderCellHtml, spreadsheetField, clipboardCodec };
