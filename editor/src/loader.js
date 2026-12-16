let loading = null;

function ensureStylesheet() {
  if (document.querySelector('link[data-markdown-editor-style="true"]')) return;
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = "/editor/markdown-editor.css";
  link.dataset.markdownEditorStyle = "true";
  document.head.appendChild(link);
}

function loadEditor() {
  if (!loading) {
    ensureStylesheet();
    loading = import("/editor/markdown-editor.js");
  }
  return loading;
}

function scan() {
  const hosts = document.querySelectorAll(
    '.md-workbench-host[data-md-armed="true"]:not([data-md-ready])'
  );
  if (!hosts.length) return;
  loadEditor()
    .then((module) => {
      hosts.forEach((host) => {
        if (host.dataset.mdReady) return;
        host.dataset.mdReady = "pending";
        try {
          module.initWorkbench(host);
          host.dataset.mdReady = "true";
        } catch (error) {
          host.dataset.mdReady = "failed";
          console.error("[markdown-editor] initialization failed", error);
        }
      });
    })
    .catch((error) => {
      console.error("[markdown-editor] failed to load module", error);
    });
}

const observer = new MutationObserver(scan);
observer.observe(document.documentElement, {
  childList: true,
  subtree: true,
  attributes: true,
  attributeFilter: ["data-md-armed"],
});

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", scan, { once: true });
} else {
  scan();
}
