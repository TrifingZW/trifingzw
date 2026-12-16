use api::content::{HomeContent, get_home_content};
use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::components::A;
use ui::{EmptyState, ExternalLink, SectionHeader};

use crate::components::ErrorState;

/// 首页
#[component]
pub fn HomePage() -> impl IntoView {
    let content = Resource::new(|| (), |_| get_home_content());

    view! {
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match content.await {
                        Ok(content) => view! { <HomeView data=content/> }.into_any(),
                        Err(_) => view! { <ErrorState message="主页内容加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn HomeView(data: HomeContent) -> impl IntoView {
    let site = data.site;
    let articles = data.articles;
    let portfolio = data.portfolio;
    let projects = data.projects;

    view! {
        <Title text="TrifingZW"/>
        <Meta name="description" content=site.headline.clone()/>

        <section class="hero">
            <svg
                class="hero-lines"
                viewBox="0 0 1440 900"
                preserveAspectRatio="none"
                aria-hidden="true"
                focusable="false"
            >
                <line class="hero-line hero-line-ink-3" x1="837" y1="900" x2="1440" y2="151"/>
                <polygon class="hero-slash-red" points="860,900 1010,900 1440,366 1440,180"/>
                <line class="hero-line hero-line-signal-thin" x1="1034" y1="900" x2="1440" y2="396"/>
            </svg>
            <div class="hero-content">
                <p class="hero-kicker">{site.headline.clone()}</p>
                <h1 class="hero-name">{site.name.clone()}</h1>
                <p class="hero-bio">{site.bio.clone()}</p>
                <div class="hero-links">
                    {site
                        .links
                        .into_iter()
                        .map(|link| {
                            view! { <ExternalLink href=link.url>{link.label}</ExternalLink> }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="hero-index" aria-hidden="true">
                "01"
            </div>
        </section>

        <section class="home-section">
            <SectionHeader index="01" title="最新文章" note="LATEST WRITING"/>
            {if articles.is_empty() {
                view! { <EmptyState message="暂无文章"/> }.into_any()
            } else {
                view! {
                    <div class="content-list">
                        {articles
                            .into_iter()
                            .enumerate()
                            .map(|(index, article)| {
                                view! {
                                    <A
                                        href=format!("/articles/{}", article.slug)
                                        attr:class="content-row"
                                    >
                                        <span class="content-row-index">
                                            {format!("{:02}", index + 1)}
                                        </span>
                                        <span class="content-row-main">
                                            <span class="content-row-title">{article.title}</span>
                                            <span class="content-row-summary">
                                                {article.summary}
                                            </span>
                                        </span>
                                        <span class="content-row-meta">{article.published_at}</span>
                                    </A>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            }}
            <div class="section-more">
                <A href="/articles" attr:class="text-link">"查看全部文章"</A>
            </div>
        </section>

        <section class="home-section">
            <SectionHeader index="02" title="精选作品" note="SELECTED WORK"/>
            {if portfolio.is_empty() {
                view! { <EmptyState message="暂无作品"/> }.into_any()
            } else {
                view! {
                    <div class="content-list">
                        {portfolio
                            .into_iter()
                            .enumerate()
                            .map(|(index, item)| {
                                view! {
                                    <A
                                        href=format!("/portfolio/{}", item.slug)
                                        attr:class="content-row"
                                    >
                                        <span class="content-row-index">
                                            {format!("{:02}", index + 1)}
                                        </span>
                                        <span class="content-row-main">
                                            <span class="content-row-title">{item.title}</span>
                                            <span class="content-row-summary">{item.summary}</span>
                                        </span>
                                        <span class="content-row-meta">{item.published_at}</span>
                                    </A>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            }}
            <div class="section-more">
                <A href="/portfolio" attr:class="text-link">"查看作品集"</A>
            </div>
        </section>

        <section class="home-section">
            <SectionHeader index="03" title="开源项目" note="OPEN SOURCE"/>
            {if projects.is_empty() {
                view! { <EmptyState message="暂无开源项目"/> }.into_any()
            } else {
                view! {
                    <div class="content-list">
                        {projects
                            .into_iter()
                            .enumerate()
                            .map(|(index, project)| {
                                view! {
                                    <A
                                        href=format!("/open-source/{}", project.slug)
                                        attr:class="content-row"
                                    >
                                        <span class="content-row-index">
                                            {format!("{:02}", index + 1)}
                                        </span>
                                        <span class="content-row-main">
                                            <span class="content-row-title">{project.name}</span>
                                            <span class="content-row-summary">
                                                {project.summary}
                                            </span>
                                        </span>
                                        <span class="content-row-meta">{project.published_at}</span>
                                    </A>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            }}
            <div class="section-more">
                <A href="/open-source" attr:class="text-link">"查看全部项目"</A>
            </div>
        </section>

        <section class="home-section home-docs">
            <SectionHeader index="04" title="文档" note="DOCUMENTATION"/>
            <div class="docs-teaser">
                <p>"记录工具、流程与实践笔记。"</p>
                <A href="/docs" attr:class="text-link">"浏览文档"</A>
            </div>
        </section>
    }
}
