use leptos::prelude::*;
use leptos_router::components::{A, Outlet};

/// 公开站点布局
#[component]
pub fn PublicLayout() -> impl IntoView {
    view! {
        <div class="site-shell">
            <a class="skip-link" href="#main-content">"跳到主要内容"</a>
            <SiteHeader/>
            <main id="main-content" class="site-main">
                <Outlet/>
            </main>
            <SiteFooter/>
        </div>
    }
}

/// 顶部品牌与主导航
#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        <header class="site-header">
            <A href="/" exact=true attr:class="brand">
                <span class="brand-mark" aria-hidden="true">"T"</span>
                <span class="brand-name">"TRIFINGZW"</span>
            </A>
            <nav class="site-nav" aria-label="主导航">
                <ul>
                    <li>
                        <A href="/" exact=true>
                            <span class="nav-index">"01"</span>
                            "主页"
                        </A>
                    </li>
                    <li>
                        <A href="/articles">
                            <span class="nav-index">"02"</span>
                            "文章"
                        </A>
                    </li>
                    <li>
                        <A href="/docs">
                            <span class="nav-index">"03"</span>
                            "文档"
                        </A>
                    </li>
                    <li>
                        <A href="/portfolio">
                            <span class="nav-index">"04"</span>
                            "作品"
                        </A>
                    </li>
                    <li>
                        <A href="/open-source">
                            <span class="nav-index">"05"</span>
                            "开源"
                        </A>
                    </li>
                </ul>
            </nav>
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
