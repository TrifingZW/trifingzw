---
name = "Leptos Axum SSR Workspace"
summary = "可复用的 Rust Leptos + Axum SSR 分层工作区模板。"
repo_url = "https://github.com/TrifingZW/trifingzw"
language = "Rust"
license = "MIT"
published_at = "2026-12-01T10:00:00Z"
updated_at = "2026-12-15T10:00:00Z"
tags = ["Rust", "Leptos", "Template"]
archived = false
featured = true
order = 1
---

一个按职责拆分为多个 crate 的服务端渲染工作区模板。

## 分层

- `domain`：纯领域模型与业务规则。
- `infra`：配置、数据库、认证、内容加载。
- `api`：Server Functions 与 DTO。
- `ui`：通用 UI 组件。
- `app`：页面与路由。
- `server`：服务端入口与中间件。
- `frontend`：WASM 水合入口。
