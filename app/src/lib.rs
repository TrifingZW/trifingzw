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
    components::{FlatRoutes, Route, Router},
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
                <script type="module" src="/editor/loader.js"></script>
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
    let is_routing = RwSignal::new(false);

    view! {
        <Stylesheet id="leptos" href="/pkg/trifingzw.css"/>
        <Title text="TrifingZW"/>

        <Router set_is_routing=is_routing>
            <div class="route-progress" class:is-active=move || is_routing.get()></div>
            <FlatRoutes
                fallback=|| view! { <PublicLayout><NotFound/></PublicLayout> }
                transition=true
            >
                <Route
                    path=path!("")
                    view=|| view! { <PublicLayout><HomePage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("articles")
                    view=|| view! { <PublicLayout><ArticleListPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("articles/:slug")
                    view=|| view! { <PublicLayout><ArticleDetailPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("docs")
                    view=|| view! { <PublicLayout><DocIndexPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("docs/:slug")
                    view=|| view! { <PublicLayout><DocDetailPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("portfolio")
                    view=|| view! { <PublicLayout><PortfolioListPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("portfolio/:slug")
                    view=|| view! { <PublicLayout><PortfolioDetailPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("open-source")
                    view=|| view! { <PublicLayout><OpenSourceListPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("open-source/:slug")
                    view=|| view! { <PublicLayout><OpenSourceDetailPage/></PublicLayout> }
                    ssr=SsrMode::Async
                />

                <Route
                    path=path!("console/login")
                    view=ConsoleLoginPage
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console")
                    view=|| view! { <ConsoleLayout><ConsoleDashboardPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/articles")
                    view=|| view! { <ConsoleLayout><ConsoleArticleListPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/articles/new")
                    view=|| view! { <ConsoleLayout><ConsoleArticleEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/articles/:id")
                    view=|| view! { <ConsoleLayout><ConsoleArticleEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/docs")
                    view=|| view! { <ConsoleLayout><ConsoleDocListPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/docs/new")
                    view=|| view! { <ConsoleLayout><ConsoleDocEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/docs/:id")
                    view=|| view! { <ConsoleLayout><ConsoleDocEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/portfolio")
                    view=|| view! { <ConsoleLayout><ConsolePortfolioListPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/portfolio/new")
                    view=|| view! { <ConsoleLayout><ConsolePortfolioEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/portfolio/:id")
                    view=|| view! { <ConsoleLayout><ConsolePortfolioEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/open-source")
                    view=|| view! { <ConsoleLayout><ConsoleOpenSourceListPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/open-source/new")
                    view=|| view! { <ConsoleLayout><ConsoleOpenSourceEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/open-source/:id")
                    view=|| view! { <ConsoleLayout><ConsoleOpenSourceEditorPage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
                <Route
                    path=path!("console/site")
                    view=|| view! { <ConsoleLayout><ConsoleSitePage/></ConsoleLayout> }
                    ssr=SsrMode::Async
                />
            </FlatRoutes>
        </Router>
    }
}
