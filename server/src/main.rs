//! 服务端入口：装配配置、数据库、路由与 HTTP/HTTPS 监听。

mod middleware;
mod transport;

use std::{
    fs,
    net::SocketAddr,
    path::{Path, PathBuf},
};

use axum::Router;
use infra::{
    AppConfig, AppError, AppState,
    auth::Keys,
    content::{ImportOutcome, import_legacy_content},
    db, telemetry,
};
use leptos::{config::LeptosOptions, prelude::provide_context};
use leptos_axum::{LeptosRoutes, generate_route_list};
use tower_http::services::ServeDir;

use crate::{middleware::with_layers, transport::serve};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1) 初始化日志，守卫需存活至进程退出
    let _guard = telemetry::init();

    // 2) 加载应用配置与 Leptos 选项
    let config = AppConfig::load()?;
    let leptos_options = leptos::config::get_configuration(None)?.leptos_options;

    // 3) 确保站点根目录存在，缺失会导致静态资源与 404 处理失败
    fs::create_dir_all(leptos_options.site_root.as_ref())?;

    // 4) /pkg 独立挂载，以提供预压缩产物、条件请求与 304
    let pkg_dir =
        PathBuf::from(leptos_options.site_root.as_ref()).join(leptos_options.site_pkg_dir.as_ref());

    // 5) 构建 JWT 密钥，确保认证配置在数据库副作用前校验
    let keys = Keys::new(&config.auth.jwt_secret)?;

    // 6) 连接数据库并执行迁移
    let pool = db::connect(&config.database).await?;

    // 7) 空内容库时从旧文件一次性导入
    match import_legacy_content(&pool, Path::new(&config.content.dir)).await? {
        ImportOutcome::Skipped => {}
        ImportOutcome::Imported {
            articles,
            docs,
            portfolio,
            projects,
        } => {
            tracing::info!(articles, docs, portfolio, projects, "已导入初始内容");
        }
    }

    // 8) 构建全局状态
    let state = AppState {
        config,
        keys,
        leptos_options: leptos_options.clone(),
        pool,
    };

    // 9) 装配 Leptos 路由与服务端上下文
    let routes = generate_route_list(app::App);
    let router = Router::new()
        .nest_service("/pkg", ServeDir::new(&pkg_dir).precompressed_gzip().precompressed_br())
        .leptos_routes_with_context(
            &state,
            routes,
            {
                let state = state.clone();
                move || provide_context(state.clone())
            },
            {
                let leptos_options = leptos_options.clone();
                move || app::shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(app::shell))
        .with_state(state.clone());

    // 10) 挂载中间件并启动监听
    let addr = listen_addr(&state.config, &state.leptos_options)?;
    serve(with_layers(router), addr, &state.config.server).await
}

/// 解析监听地址
///
/// 开发构建沿用 cargo-leptos 注入的 [`LeptosOptions::site_addr`]；
/// release 构建使用应用配置 `[server]`。两条配置链相互独立。
fn listen_addr(config: &AppConfig, leptos_options: &LeptosOptions) -> Result<SocketAddr, AppError> {
    #[cfg(debug_assertions)]
    {
        let _ = config;
        Ok(leptos_options.site_addr)
    }

    #[cfg(not(debug_assertions))]
    {
        let _ = leptos_options;
        config.server.listen_addr()
    }
}
