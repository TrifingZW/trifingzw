#![recursion_limit = "1024"]

//! 应用层：装配页面、元信息与路由。

mod components;
mod console;
mod pages;

use crate::{
    components::PublicLayout,
    console::{
        ConsoleArticleEditorPage, ConsoleArticleListPage, ConsoleDashboardPage,
        ConsoleDocEditorPage, ConsoleDocListPage, ConsoleLayout, ConsoleLoginPage,
        ConsoleOpenSourceEditorPage, ConsoleOpenSourceListPage, ConsolePortfolioEditorPage,
        ConsolePortfolioListPage, ConsoleSitePage,
    },
    pages::{
        ArticleDetailPage, ArticleListPage, DocDetailPage, DocIndexPage, HomePage, NotFound,
        OpenSourceDetailPage, OpenSourceListPage, PortfolioDetailPage, PortfolioListPage,
    },
};
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    SsrMode,
    components::{ParentRoute, Route, Router, Routes},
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
            <Routes fallback=|| view! { <NotFound/> }>
                <ParentRoute path=path!("") view=PublicLayout ssr=SsrMode::Async>
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("articles") view=ArticleListPage/>
                    <Route path=path!("articles/:slug") view=ArticleDetailPage/>
                    <Route path=path!("docs") view=DocIndexPage/>
                    <Route path=path!("docs/:slug") view=DocDetailPage/>
                    <Route path=path!("portfolio") view=PortfolioListPage/>
                    <Route path=path!("portfolio/:slug") view=PortfolioDetailPage/>
                    <Route path=path!("open-source") view=OpenSourceListPage/>
                    <Route path=path!("open-source/:slug") view=OpenSourceDetailPage/>
                </ParentRoute>

                <Route path=path!("console/login") view=ConsoleLoginPage/>
                <ParentRoute path=path!("console") view=ConsoleLayout ssr=SsrMode::Async>
                    <Route path=path!("") view=ConsoleDashboardPage/>
                    <Route path=path!("articles") view=ConsoleArticleListPage/>
                    <Route path=path!("articles/new") view=ConsoleArticleEditorPage/>
                    <Route path=path!("articles/:id") view=ConsoleArticleEditorPage/>
                    <Route path=path!("docs") view=ConsoleDocListPage/>
                    <Route path=path!("docs/new") view=ConsoleDocEditorPage/>
                    <Route path=path!("docs/:id") view=ConsoleDocEditorPage/>
                    <Route path=path!("portfolio") view=ConsolePortfolioListPage/>
                    <Route path=path!("portfolio/new") view=ConsolePortfolioEditorPage/>
                    <Route path=path!("portfolio/:id") view=ConsolePortfolioEditorPage/>
                    <Route path=path!("open-source") view=ConsoleOpenSourceListPage/>
                    <Route path=path!("open-source/new") view=ConsoleOpenSourceEditorPage/>
                    <Route path=path!("open-source/:id") view=ConsoleOpenSourceEditorPage/>
                    <Route path=path!("site") view=ConsoleSitePage/>
                </ParentRoute>
            </Routes>
        </Router>
    }
}
