use leptos::{ev, prelude::*};
use leptos_router::{components::A, hooks::use_location};

/// 公开站点布局
#[component]
pub fn PublicLayout(children: Children) -> impl IntoView {
    view! {
        <div class="site-shell">
            <a class="skip-link" href="#main-content">"跳到主要内容"</a>
            <SiteHeader/>
            <main id="main-content" class="site-main">
                {children()}
            </main>
            <SiteFooter/>
        </div>
    }
}

fn nav_index(path: &str) -> i32 {
    if path == "/" {
        0
    } else if path == "/articles" || path.starts_with("/articles/") {
        1
    } else if path == "/docs" || path.starts_with("/docs/") {
        2
    } else if path == "/portfolio" || path.starts_with("/portfolio/") {
        3
    } else if path == "/open-source" || path.starts_with("/open-source/") {
        4
    } else {
        -1
    }
}

/// 顶部品牌与主导航
#[component]
pub fn SiteHeader() -> impl IntoView {
    let menu_open = RwSignal::new(false);
    let floating = RwSignal::new(false);
    let location = use_location();
    let active_index = {
        let location = location.clone();
        move || nav_index(&location.pathname.get())
    };

    Effect::new({
        let location = location.clone();
        move |_| {
            location.pathname.track();
            menu_open.set(false);
            floating.set(false);
        }
    });

    let scroll_handle = window_event_listener(ev::scroll, move |_| {
        let y = window().scroll_y().unwrap_or(0.0);
        floating.set(y > 8.0);
    });
    on_cleanup(move || scroll_handle.remove());

    view! {
        <header
            class="site-header"
            class:is-menu-open=move || menu_open.get()
            class:is-floating=move || floating.get()
        >
            <div class="header-inner">
                <A href="/" exact=true attr:class="brand">
                    <span class="brand-mark" aria-hidden="true">
                        <span class="brand-glyph">"T"</span>
                    </span>
                    <span class="brand-copy">
                        <span class="brand-name">"TRIFINGZW"</span>
                        <span class="brand-tagline">"PERSONAL ARCHIVE / 2026"</span>
                    </span>
                </A>

                <button
                    class="nav-toggle"
                    class:is-open=move || menu_open.get()
                    type="button"
                    aria-controls="site-nav"
                    aria-expanded=move || menu_open.get().to_string()
                    aria-label="切换主导航"
                    on:click=move |_| menu_open.update(|open| *open = !*open)
                >
                    <span class="nav-toggle-label">
                        {move || if menu_open.get() { "关闭" } else { "菜单" }}
                    </span>
                    <span class="nav-toggle-bars" aria-hidden="true">
                        <span class="nav-toggle-bar-1"></span>
                        <span class="nav-toggle-bar-2"></span>
                    </span>
                </button>

                <nav
                    id="site-nav"
                    class="site-nav"
                    class:is-open=move || menu_open.get()
                    aria-label="主导航"
                >
                    <div class="site-nav-rail">
                        <span
                            class="site-nav-indicator"
                            class:is-hidden=move || active_index() < 0
                            style=move || format!("--nav-index: {}", active_index().max(0))
                            aria-hidden="true"
                        ></span>
                        <ul class="site-nav-list" on:click=move |_| menu_open.set(false)>
                            <li>
                                <A href="/" exact=true attr:class="nav-link">
                                    <span class="nav-index">"01"</span>
                                    <span class="nav-copy">
                                        <span class="nav-label">"主页"</span>
                                        <span class="nav-label-en">"HOME"</span>
                                    </span>
                                </A>
                            </li>
                            <li>
                                <A href="/articles" attr:class="nav-link">
                                    <span class="nav-index">"02"</span>
                                    <span class="nav-copy">
                                        <span class="nav-label">"文章"</span>
                                        <span class="nav-label-en">"WRITING"</span>
                                    </span>
                                </A>
                            </li>
                            <li>
                                <A href="/docs" attr:class="nav-link">
                                    <span class="nav-index">"03"</span>
                                    <span class="nav-copy">
                                        <span class="nav-label">"文档"</span>
                                        <span class="nav-label-en">"DOCS"</span>
                                    </span>
                                </A>
                            </li>
                            <li>
                                <A href="/portfolio" attr:class="nav-link">
                                    <span class="nav-index">"04"</span>
                                    <span class="nav-copy">
                                        <span class="nav-label">"作品"</span>
                                        <span class="nav-label-en">"WORKS"</span>
                                    </span>
                                </A>
                            </li>
                            <li>
                                <A href="/open-source" attr:class="nav-link">
                                    <span class="nav-index">"05"</span>
                                    <span class="nav-copy">
                                        <span class="nav-label">"开源"</span>
                                        <span class="nav-label-en">"SOURCE"</span>
                                    </span>
                                </A>
                            </li>
                        </ul>
                    </div>
                </nav>
            </div>
        </header>
    }
}

/// 页脚
#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="footer-grid">
                <p class="footer-brand">"TRIFINGZW"</p>
                <p class="footer-note">"个人网站 · Rust / Leptos / Axum"</p>
                <p class="footer-index">"© 2026"</p>
            </div>
        </footer>
    }
}
