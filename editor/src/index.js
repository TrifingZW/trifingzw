import { basicSetup, EditorView } from "codemirror";
import { EditorSelection, EditorState, Prec } from "@codemirror/state";
import { keymap } from "@codemirror/view";
import { undo, redo, indentWithTab } from "@codemirror/commands";
import { openSearchPanel } from "@codemirror/search";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { tags } from "@lezer/highlight";
import MarkdownIt from "markdown-it";
import footnote from "markdown-it-footnote";
import taskLists from "markdown-it-task-lists";
import DOMPurify from "dompurify";
import hljs from "highlight.js/lib/core";
import bash from "highlight.js/lib/languages/bash";
import c from "highlight.js/lib/languages/c";
import cpp from "highlight.js/lib/languages/cpp";
import css from "highlight.js/lib/languages/css";
import go from "highlight.js/lib/languages/go";
import java from "highlight.js/lib/languages/java";
import javascript from "highlight.js/lib/languages/javascript";
import json from "highlight.js/lib/languages/json";
import markdownHighlight from "highlight.js/lib/languages/markdown";
import python from "highlight.js/lib/languages/python";
import rust from "highlight.js/lib/languages/rust";
import shell from "highlight.js/lib/languages/shell";
import sql from "highlight.js/lib/languages/sql";
import typescript from "highlight.js/lib/languages/typescript";
import xml from "highlight.js/lib/languages/xml";
import yaml from "highlight.js/lib/languages/yaml";

const asDefault = (value) => value?.default ?? value;
const purify = asDefault(DOMPurify);
const highlightJs = asDefault(hljs);

const highlightLanguages = {
  bash,
  c,
  cpp,
  css,
  go,
  java,
  javascript,
  json,
  markdown: markdownHighlight,
  python,
  rust,
  shell,
  sql,
  typescript,
  xml,
  yaml,
};
Object.entries(highlightLanguages).forEach(([name, language]) => {
  highlightJs.registerLanguage(name, asDefault(language));
});

const markdownIt = new MarkdownIt({
  html: true,
  linkify: true,
  breaks: false,
  highlight(code, language) {
    if (language && highlightJs.getLanguage(language)) {
      try {
        return `<pre class="hljs"><code>${highlightJs.highlight(code, {
          language,
          ignoreIllegals: true,
        }).value}</code></pre>`;
      } catch {
        // Fall back to escaped source when highlighting fails.
      }
    }
    return `<pre class="hljs"><code>${escapeHtml(code)}</code></pre>`;
  },
});
markdownIt.use(asDefault(footnote));
markdownIt.use(asDefault(taskLists), { enabled: true, label: false });

const defaultLinkOpen =
  markdownIt.renderer.rules.link_open ||
  ((tokens, index, options, _env, self) => self.renderToken(tokens, index, options));
markdownIt.renderer.rules.link_open = (tokens, index, options, env, self) => {
  tokens[index].attrSet("target", "_blank");
  tokens[index].attrSet("rel", "noopener noreferrer");
  return defaultLinkOpen(tokens, index, options, env, self);
};

const syntaxTheme = HighlightStyle.define([
  { tag: tags.heading, color: "var(--signal-deep)", fontWeight: "800" },
  { tag: tags.strong, fontWeight: "800", color: "var(--ink)" },
  { tag: tags.emphasis, fontStyle: "italic" },
  { tag: tags.strikethrough, textDecoration: "line-through" },
  { tag: tags.link, color: "var(--signal-deep)", textDecoration: "underline" },
  { tag: tags.url, color: "var(--muted)" },
  { tag: tags.monospace, color: "var(--signal-deep)" },
  { tag: tags.quote, color: "var(--muted)" },
  { tag: tags.list, color: "var(--signal-deep)" },
  { tag: tags.contentSeparator, color: "var(--signal)" },
  { tag: tags.keyword, color: "var(--signal-deep)", fontWeight: "700" },
  { tag: tags.string, color: "var(--ink-soft)" },
  { tag: tags.comment, color: "var(--muted)", fontStyle: "italic" },
]);

const editorTheme = EditorView.theme(
  {
    "&": {
      height: "100%",
      backgroundColor: "var(--paper)",
      color: "var(--ink)",
      fontSize: "0.9rem",
    },
    "&.cm-focused": { outline: "none" },
    ".cm-content": {
      padding: "18px 16px",
      fontFamily: "var(--font-mono)",
      lineHeight: "1.75",
      caretColor: "var(--signal-deep)",
    },
    ".cm-scroller": {
      fontFamily: "var(--font-mono)",
      overflow: "auto",
      minHeight: "0",
    },
    ".cm-gutters": {
      borderRight: "1px solid rgba(17, 16, 14, 0.14)",
      backgroundColor: "var(--paper-deep)",
      color: "var(--muted)",
    },
    ".cm-activeLine": { backgroundColor: "rgba(225, 59, 45, 0.06)" },
    ".cm-activeLineGutter": {
      backgroundColor: "rgba(225, 59, 45, 0.12)",
      color: "var(--signal-deep)",
    },
    ".cm-selectionBackground, .cm-content ::selection": {
      backgroundColor: "rgba(225, 59, 45, 0.2)",
    },
    "&.cm-focused .cm-selectionBackground": {
      backgroundColor: "rgba(225, 59, 45, 0.25)",
    },
    ".cm-cursor, .cm-dropCursor": {
      borderLeftColor: "var(--signal-deep)",
      borderLeftWidth: "2px",
    },
    ".cm-panels": {
      backgroundColor: "var(--paper-raised)",
      color: "var(--ink)",
    },
    ".cm-panel.cm-search input, .cm-panel.cm-search button": {
      fontFamily: "var(--font-mono)",
      fontSize: "0.75rem",
      border: "1px solid var(--ink)",
      borderRadius: "0",
      backgroundColor: "var(--paper)",
      color: "var(--ink)",
    },
    ".cm-foldPlaceholder": {
      border: "0",
      backgroundColor: "var(--ink)",
      color: "var(--paper-inverse)",
    },
    ".cm-tooltip": {
      border: "2px solid var(--ink)",
      borderRadius: "0",
      backgroundColor: "var(--paper-raised)",
      color: "var(--ink)",
    },
  },
  { dark: false }
);

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (character) => {
    switch (character) {
      case "&":
        return "&amp;";
      case "<":
        return "&lt;";
      case ">":
        return "&gt;";
      case '"':
        return "&quot;";
      default:
        return "&#39;";
    }
  });
}

function createTool(label, title, onClick) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "md-tool";
  button.title = title;
  button.setAttribute("aria-label", title);
  button.textContent = label;
  button.addEventListener("click", (event) => {
    event.preventDefault();
    onClick();
  });
  return button;
}

function createGroup(...children) {
  const group = document.createElement("div");
  group.className = "md-tool-group";
  children.forEach((child) => group.appendChild(child));
  return group;
}

function transformLines(view, transform) {
  const { state } = view;
  const selection = state.selection.main;
  const first = state.doc.lineAt(selection.from);
  const last = state.doc.lineAt(selection.to);
  const lines = [];
  for (let number = first.number; number <= last.number; number += 1) {
    lines.push(state.doc.line(number).text);
  }
  const next = transform(lines).join("\n");
  view.dispatch({
    changes: { from: first.from, to: last.to, insert: next },
    selection: { anchor: first.from + next.length },
    userEvent: "input",
    scrollIntoView: true,
  });
  view.focus();
}

function toggleLinePrefix(view, prefix, match) {
  transformLines(view, (lines) => {
    const allMatched = lines.every((line) => match.test(line.replace(/^\s*/, "")));
    return lines.map((line, index) => {
      const indent = (line.match(/^\s*/) || [""])[0];
      let body = line.slice(indent.length);
      if (allMatched) {
        return `${indent}${body.replace(match, "")}`;
      }
      body = body.replace(
        /^(?:#{1,6}\s+|>\s?|[-*+]\s+(?:\[[ xX]\]\s+)?|\d+\.\s+)/,
        ""
      );
      const value = typeof prefix === "function" ? prefix(index, lines.length) : prefix;
      return `${indent}${value}${body}`;
    });
  });
}

function wrapSelection(view, before, after, placeholder) {
  const { state } = view;
  const transaction = state.update(
    state.changeByRange((range) => {
      const selected = state.sliceDoc(range.from, range.to);
      if (
        selected.length >= before.length + after.length &&
        selected.startsWith(before) &&
        selected.endsWith(after)
      ) {
        const inner = selected.slice(before.length, selected.length - after.length);
        return {
          changes: { from: range.from, to: range.to, insert: inner },
          range: EditorSelection.range(range.from, range.from + inner.length),
        };
      }
      const text = selected || placeholder;
      return {
        changes: { from: range.from, to: range.to, insert: `${before}${text}${after}` },
        range: EditorSelection.range(
          range.from + before.length,
          range.from + before.length + text.length
        ),
      };
    }),
    { scrollIntoView: true, userEvent: "input" }
  );
  view.dispatch(transaction);
  view.focus();
}

function insertLink(view, isImage) {
  const { state } = view;
  const selection = state.selection.main;
  const selected = state.sliceDoc(selection.from, selection.to);
  const label = selected || (isImage ? "图片描述" : "链接文本");
  const url = "https://";
  const insert = isImage ? `![${label}](${url})` : `[${label}](${url})`;
  const labelStart = selection.from + (isImage ? 2 : 1);
  const urlStart = labelStart + label.length + 2;
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert },
    selection: EditorSelection.single(urlStart, urlStart + url.length),
    scrollIntoView: true,
    userEvent: "input",
  });
  view.focus();
}

function insertBlock(view, text, selectionFrom, selectionTo) {
  const { state } = view;
  const selection = state.selection.main;
  const from = selection.from;
  view.dispatch({
    changes: { from: selection.from, to: selection.to, insert: text },
    selection: EditorSelection.single(
      from + (selectionFrom ?? text.length),
      from + (selectionTo ?? selectionFrom ?? text.length)
    ),
    scrollIntoView: true,
    userEvent: "input",
  });
  view.focus();
}

function extractOutline(doc) {
  const items = [];
  let fenced = false;
  for (let number = 1; number <= doc.lines; number += 1) {
    const text = doc.line(number).text;
    if (/^\s*(```+|~~~+)/.test(text)) {
      fenced = !fenced;
      continue;
    }
    if (fenced) continue;
    const match = text.match(/^(#{1,6})\s+(.+?)\s*#*\s*$/);
    if (match) {
      items.push({
        level: match[1].length,
        text: match[2].replace(/[*_`~]/g, "").trim(),
        line: number,
      });
    }
  }
  return items;
}

function statusStats(text) {
  const characters = [...text].length;
  const words =
    (text.match(/[A-Za-z0-9_]+/g) || []).length +
    (text.match(/[\u3400-\u9fff]/g) || []).length;
  return { characters, words };
}

export function initWorkbench(host) {
  if (host.dataset.mdReady === "true") return;
  const source = host.querySelector("textarea.md-source");
  if (!source) return;

  host.classList.add("is-enhanced");
  source.hidden = true;

  const workbench = document.createElement("div");
  workbench.className = "md-workbench";
  workbench.setAttribute("role", "group");
  workbench.setAttribute("aria-label", "Markdown 正文编辑器");
  workbench.dataset.mode = window.matchMedia("(max-width: 820px)").matches ? "editor" : "split";

  const toolbar = document.createElement("div");
  toolbar.className = "md-toolbar";
  toolbar.setAttribute("role", "toolbar");
  toolbar.setAttribute("aria-label", "Markdown 编辑工具栏");

  const workspace = document.createElement("div");
  workspace.className = "md-workspace";

  const editorPane = document.createElement("div");
  editorPane.className = "md-editor-pane";
  const editorHost = document.createElement("div");
  editorHost.className = "md-editor-host";

  const outline = document.createElement("aside");
  outline.className = "md-outline";
  outline.setAttribute("aria-label", "文档大纲");
  const outlineTitle = document.createElement("p");
  outlineTitle.className = "md-outline-title";
  outlineTitle.textContent = "大纲";
  const outlineList = document.createElement("div");
  outlineList.className = "md-outline-list";
  outline.append(outlineTitle, outlineList);

  const previewPane = document.createElement("div");
  previewPane.className = "md-preview-pane";
  const previewHeader = document.createElement("div");
  previewHeader.className = "md-preview-header";
  const previewTitle = document.createElement("span");
  previewTitle.textContent = "实时预览";
  const previewStatus = document.createElement("span");
  previewStatus.className = "md-preview-status";
  previewStatus.textContent = "等待输入";
  previewHeader.append(previewTitle, previewStatus);
  const preview = document.createElement("div");
  preview.className = "md-preview markdown-body";
  previewPane.append(previewHeader, preview);

  editorPane.append(editorHost, outline);
  workspace.append(editorPane, previewPane);

  const statusBar = document.createElement("div");
  statusBar.className = "md-statusbar";
  const statusPosition = document.createElement("span");
  statusPosition.textContent = "行 1，列 1";
  const statusCount = document.createElement("span");
  statusCount.textContent = "0 字符 · 0 词";
  const statusHint = document.createElement("span");
  statusHint.className = "md-status-hint";
  statusHint.textContent = "Ctrl/Cmd + S 保存";
  statusBar.append(statusPosition, statusCount, statusHint);

  workbench.append(toolbar, workspace, statusBar);
  host.appendChild(workbench);

  let previewFrame = 0;
  let immersed = false;

  const updatePreview = () => {
    const text = view.state.doc.toString();
    try {
      const rendered = markdownIt.render(text);
      preview.innerHTML = purify.sanitize(rendered, {
        ADD_TAGS: ["input"],
        ADD_ATTR: ["disabled", "checked", "type", "target", "rel"],
      });
      previewStatus.textContent = "已同步";
    } catch (error) {
      previewStatus.textContent = "预览失败";
      console.error("[markdown-editor] preview failed", error);
    }
  };

  const updateOutline = () => {
    const items = extractOutline(view.state.doc);
    outlineList.replaceChildren();
    if (!items.length) {
      const empty = document.createElement("p");
      empty.className = "md-outline-empty";
      empty.textContent = "暂无标题";
      outlineList.appendChild(empty);
      return;
    }
    items.forEach((item) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "md-outline-item";
      button.style.paddingLeft = `${8 + (item.level - 1) * 12}px`;
      button.textContent = item.text;
      button.title = `跳转到第 ${item.line} 行`;
      button.addEventListener("click", () => {
        const line = view.state.doc.line(item.line);
        view.dispatch({
          selection: EditorSelection.cursor(line.from),
          effects: EditorView.scrollIntoView(line.from, { y: "center" }),
        });
        view.focus();
      });
      outlineList.appendChild(button);
    });
  };

  const updateStatus = () => {
    const selection = view.state.selection.main;
    const line = view.state.doc.lineAt(selection.head);
    statusPosition.textContent = `行 ${line.number}，列 ${selection.head - line.from + 1}`;
    const { characters, words } = statusStats(view.state.doc.toString());
    statusCount.textContent = `${characters} 字符 · ${words} 词`;
  };

  const scheduleUpdate = () => {
    if (previewFrame) return;
    previewFrame = requestAnimationFrame(() => {
      previewFrame = 0;
      updatePreview();
      updateOutline();
      updateStatus();
    });
  };

  const syncSource = () => {
    source.value = view.state.doc.toString();
    source.dispatchEvent(new Event("input", { bubbles: true }));
  };

  const modeButtons = new Map();
  const setMode = (mode) => {
    workbench.dataset.mode = mode;
    modeButtons.forEach((button, key) => {
      const active = key === mode;
      button.classList.toggle("is-active", active);
      button.setAttribute("aria-pressed", active ? "true" : "false");
    });
  };

  const setImmersion = (value) => {
    immersed = value;
    workbench.classList.toggle("is-immersive", value);
    document.body.classList.toggle("md-immersive-active", value);
    immersiveButton.textContent = value ? "退出沉浸" : "沉浸";
    immersiveButton.classList.toggle("is-active", value);
    immersiveButton.setAttribute("aria-pressed", value ? "true" : "false");
  };

  const immersiveButton = createTool("沉浸", "切换沉浸写作 (Esc 退出)", () => {
    setImmersion(!immersed);
  });
  immersiveButton.classList.add("md-tool-mode");
  immersiveButton.setAttribute("aria-pressed", "false");

  const outlineButton = createTool("大纲", "切换文档大纲", () => {
    const open = workbench.classList.toggle("is-outline-open");
    outlineButton.classList.toggle("is-active", open);
    outlineButton.setAttribute("aria-pressed", open ? "true" : "false");
  });
  outlineButton.classList.add("md-tool-mode");
  outlineButton.setAttribute("aria-pressed", "false");

  const modeButton = (label, title, mode) => {
    const button = createTool(label, title, () => setMode(mode));
    button.classList.add("md-tool-mode");
    button.setAttribute("aria-pressed", "false");
    modeButtons.set(mode, button);
    return button;
  };

  const mainTools = document.createElement("div");
  mainTools.className = "md-toolbar-main";
  mainTools.append(
    createGroup(
      createTool("↶", "撤销 (Ctrl+Z)", () => undo(view)),
      createTool("↷", "重做 (Ctrl+Shift+Z)", () => redo(view))
    ),
    createGroup(
      createTool("H", "二级标题", () => toggleLinePrefix(view, "## ", /^#{1,6}\s+/)),
      createTool("B", "粗体 (Ctrl+B)", () => wrapSelection(view, "**", "**", "粗体文本")),
      createTool("I", "斜体 (Ctrl+I)", () => wrapSelection(view, "*", "*", "斜体文本")),
      createTool("S", "删除线", () => wrapSelection(view, "~~", "~~", "删除文本")),
      createTool("</>", "行内代码", () => wrapSelection(view, "`", "`", "代码"))
    ),
    createGroup(
      createTool("“", "引用", () => toggleLinePrefix(view, "> ", /^>\s?/)),
      createTool("•", "无序列表", () => toggleLinePrefix(view, "- ", /^[-*+]\s+/)),
      createTool(
        "1.",
        "有序列表",
        () => toggleLinePrefix(view, (index) => `${index + 1}. `, /^\d+\.\s+/)
      ),
      createTool("☑", "任务列表", () => toggleLinePrefix(view, "- [ ] ", /^- \[[ xX]\]\s+/))
    ),
    createGroup(
      createTool("链接", "插入链接 (Ctrl+K)", () => insertLink(view, false)),
      createTool("图片", "插入图片", () => insertLink(view, true)),
      createTool("{ }", "代码块", () => insertBlock(view, "```\n\n```", 4, 4)),
      createTool("▦", "插入表格", () =>
        insertBlock(view, "\n| 列 1 | 列 2 |\n| --- | --- |\n| 内容 | 内容 |\n")
      ),
      createTool("—", "分隔线", () => insertBlock(view, "\n\n---\n\n")),
      createTool("查找", "查找与替换 (Ctrl+F)", () => openSearchPanel(view))
    )
  );

  const splitButton = modeButton("分栏", "分栏预览", "split");
  const modeGroup = createGroup(
    splitButton,
    modeButton("编辑", "仅编辑", "editor"),
    modeButton("预览", "仅预览", "preview"),
    outlineButton,
    immersiveButton
  );
  modeGroup.className = "md-toolbar-modes";
  toolbar.append(mainTools, modeGroup);

  if (window.matchMedia("(max-width: 820px)").matches) {
    splitButton.hidden = true;
  }

  const syncScroll = { running: false };
  let view;

  view = new EditorView({
    parent: editorHost,
    state: EditorState.create({
      doc: source.value || "",
      extensions: [
        basicSetup,
        Prec.highest(
          keymap.of([
            {
              key: "Mod-b",
              run: () => {
                wrapSelection(view, "**", "**", "粗体文本");
                return true;
              },
            },
            {
              key: "Mod-i",
              run: () => {
                wrapSelection(view, "*", "*", "斜体文本");
                return true;
              },
            },
            {
              key: "Mod-k",
              run: () => {
                insertLink(view, false);
                return true;
              },
            },
            indentWithTab,
          ])
        ),
        markdown({ base: markdownLanguage }),
        syntaxHighlighting(syntaxTheme),
        EditorView.lineWrapping,
        editorTheme,
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            syncSource();
            scheduleUpdate();
          }
          if (update.selectionSet) {
            updateStatus();
          }
        }),
      ],
    }),
  });

  view.scrollDOM.addEventListener(
    "scroll",
    () => {
      if (syncScroll.running) return;
      syncScroll.running = true;
      const maxEditor = view.scrollDOM.scrollHeight - view.scrollDOM.clientHeight;
      const ratio = maxEditor > 0 ? view.scrollDOM.scrollTop / maxEditor : 0;
      preview.scrollTop = ratio * (preview.scrollHeight - preview.clientHeight);
      requestAnimationFrame(() => {
        syncScroll.running = false;
      });
    },
    { passive: true }
  );

  const controller = new AbortController();
  document.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Escape" && immersed) {
        event.preventDefault();
        setImmersion(false);
      }
    },
    { signal: controller.signal }
  );

  const cleanupObserver = new MutationObserver(() => {
    if (host.isConnected) return;
    controller.abort();
    cleanupObserver.disconnect();
    view.destroy();
  });
  cleanupObserver.observe(document.documentElement, { childList: true, subtree: true });

  setMode(workbench.dataset.mode);
  updatePreview();
  updateOutline();
  updateStatus();
}
