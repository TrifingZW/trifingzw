#![recursion_limit = "1024"]

//! 应用层：装配页面、元信息与路由。

mod components;
mod pages;

use crate::{
    components::{SiteFooter, SiteHeader},
    pages::{
        ArticleDetailPage, ArticleListPage, DocDetailPage, DocIndexPage, HomePage, NotFound,
        OpenSourceDetailPage, OpenSourceListPage, PortfolioDetailPage, PortfolioListPage,
    },
};
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

/// HTML 文档骨架，由服务端在 SSR 时渲染
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="zh-CN">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

/// 应用根组件，装配元信息与路由
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/trifingzw.css"/>
        <Title text="TrifingZW"/>

        <Router>
            <div class="site-shell">
                <a class="skip-link" href="#main-content">"跳到主要内容"</a>
                <SiteHeader/>
                <main id="main-content" class="site-main">
                    <Routes fallback=|| view! { <NotFound/> }>
                        <Route path=path!("") view=HomePage/>
                        <Route path=path!("articles") view=ArticleListPage/>
                        <Route path=path!("articles/:slug") view=ArticleDetailPage/>
                        <Route path=path!("docs") view=DocIndexPage/>
                        <Route path=path!("docs/:slug") view=DocDetailPage/>
                        <Route path=path!("portfolio") view=PortfolioListPage/>
                        <Route path=path!("portfolio/:slug") view=PortfolioDetailPage/>
                        <Route path=path!("open-source") view=OpenSourceListPage/>
                        <Route path=path!("open-source/:slug") view=OpenSourceDetailPage/>
                    </Routes>
                </main>
                <SiteFooter/>
            </div>
        </Router>
    }
}
