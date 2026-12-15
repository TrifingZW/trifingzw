# TrifingZW

TrifingZW 个人网站，基于 Leptos + Axum SSR 工作区，按职责划分为七个 crate：

| Crate | 职责 | 编译目标 |
| --- | --- | --- |
| `domain` | 纯业务模型与领域错误，不依赖基础设施 | 通用 |
| `infra` | 配置、数据库、内容加载、JWT、会话与日志等基础设施适配 | 服务端 |
| `api` | 客户端与服务端共用的 Server Functions 与 DTO | 通用 |
| `ui` | 与业务无关的基础 UI 组件 | 通用 |
| `app` | 页面、业务组件、HTML 骨架、元信息与路由装配 | 通用 |
| `server` | 服务端二进制、中间件与 HTTP/HTTPS 监听 | 服务端 |
| `frontend` | wasm 水合入口 | 浏览器 |

依赖方向：

- `server` / `frontend` → `app`
- `app` → `ui`、`api`
- `api` → `infra` → `domain`
- `ui` → `leptos`，不依赖 `api`、`infra`、`domain` 或任何业务状态
- `server` 同时直接依赖 `infra`

## 站点路由

| 路由 | 页面 |
| --- | --- |
| `/` | 主页 |
| `/articles`、`/articles/{slug}` | 文章列表与详情 |
| `/docs`、`/docs/{slug}` | 文档总览与详情 |
| `/portfolio`、`/portfolio/{slug}` | 作品集列表与详情 |
| `/open-source`、`/open-source/{slug}` | 开源项目列表与详情 |

## 内容

公开内容以 Markdown 文件保存在 `content/` 目录，文件名即 URL 中的 `slug`：

- `content/articles/*.md`：文章
- `content/docs/*.md`：文档
- `content/portfolio/*.md`：作品集
- `content/open-source/*.md`：开源项目
- `content/site.toml`：站点资料与外部链接

内容在启动时加载并校验，`published_at` 为空或晚于当前时间时不会公开展示。正文使用 Markdown，服务端渲染并清理 HTML。

## 配置

配置文件为 `config.toml`（或 `APP_CONFIG` 指定的路径）。

- `[content].dir`：Markdown 内容根目录，默认 `content`。
- `[auth].jwt_secret`：开发构建留空时使用进程内临时密钥，重启会使现有会话失效；release 构建必须配置非空随机字符串，否则拒绝启动。
- `[server]` 的 `host`、`http_port`、`https_port` 仅用于 release 构建：
  - `host` 必须是 IP 字面量。
  - 启用 TLS 时 `http_port` 用于 HTTP → HTTPS 重定向，且不能与 `https_port` 相同。
  - 开发构建的监听地址由 cargo-leptos 注入的 `LEPTOS_SITE_ADDR` 决定（其来源于 `Cargo.toml` 的 `site-addr`）。
- `[server.tls]`：启用 TLS 时证书与私钥文件必须存在。

## 静态资源与缓存

构建产物使用固定文件名，不启用资源哈希清单。`/pkg` 由服务端独立挂载并支持条件请求与预压缩产物，缓存策略如下：

- `/api/*`：`no-store`
- `/pkg/*`：`no-cache`，依赖 `ETag` / `Last-Modified` 在文件变化时重新获取
- SSR HTML：`private, no-cache`
- 其他静态资源：`public, max-age=3600`
- 非成功响应（除 304）：`no-store`

## 数据与密码

- 数据库：SQLite，连接串见 `config.toml` 的 `[database].url`。
- 迁移：`migrations/`，启动时自动执行。
- 启动时会将历史明文密码升级为 Argon2 哈希；生产环境升级前建议备份数据库。
