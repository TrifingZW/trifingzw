use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

/// 路由未命中页面
#[component]
pub fn NotFound() -> impl IntoView {
    mark_not_found();

    view! {
        <Title text="页面不存在 | TrifingZW"/>
        <section class="not-found">
            <div class="not-found-plane" aria-hidden="true"></div>
            <p class="page-kicker">"ERROR / 404"</p>
            <h1 class="not-found-code">"404"</h1>
            <p class="not-found-text">"页面不存在或尚未发布。"</p>
            <A href="/" attr:class="ui-button">"返回主页"</A>
        </section>
    }
}

#[cfg(feature = "ssr")]
fn mark_not_found() {
    if let Some(options) = use_context::<leptos_axum::ResponseOptions>() {
        options.set_status(axum::http::StatusCode::NOT_FOUND);
    }
}

#[cfg(not(feature = "ssr"))]
fn mark_not_found() {}
