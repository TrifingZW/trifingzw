use api::content::{get_article, list_articles};
use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::{components::A, hooks::use_params_map};
use ui::EmptyState;

use crate::{
    components::{ErrorState, MarkdownBody, PageHeader, TagList},
    pages::NotFound,
};

/// 文章列表页
#[component]
pub fn ArticleListPage() -> impl IntoView {
    let articles = Resource::new(|| (), |_| list_articles());

    view! {
        <Title text="文章 | TrifingZW"/>
        <Meta name="description" content="TrifingZW 的文章列表。"/>
        <PageHeader kicker="WRITING / 文章" title="文章" summary="记录思考、实践与技术笔记。"/>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match articles.await {
                        Ok(items) if items.is_empty() => {
                            view! { <EmptyState message="暂无文章"/> }.into_any()
                        }
                        Ok(items) => {
                            view! {
                                <div class="content-list">
                                    {items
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
                                                        <span class="content-row-title">
                                                            {article.title}
                                                        </span>
                                                        <span class="content-row-summary">
                                                            {article.summary}
                                                        </span>
                                                        <span class="content-row-tags">
                                                            {article.tags.join(" / ")}
                                                        </span>
                                                    </span>
                                                    <span class="content-row-meta">
                                                        {article.published_at}
                                                    </span>
                                                </A>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }
                        Err(_) => view! { <ErrorState message="文章加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

/// 文章详情页
#[component]
pub fn ArticleDetailPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let article = Resource::new(slug, get_article);

    view! {
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match article.await {
                        Ok(Some(article)) => {
                            view! {
                                <Title text=format!("{} | TrifingZW", article.title)/>
                                <Meta name="description" content=article.summary.clone()/>
                                <article class="detail-page">
                                    <header class="page-header detail-header">
                                        <div class="page-header-plane" aria-hidden="true"></div>
                                        <p class="page-kicker">"ARTICLE / 文章"</p>
                                        <h1 class="page-title">{article.title.clone()}</h1>
                                        <p class="page-summary">{article.summary.clone()}</p>
                                        <dl class="meta-list">
                                            <div class="meta-item">
                                                <dt>"发布"</dt>
                                                <dd>{article.published_at.clone()}</dd>
                                            </div>
                                            <div class="meta-item">
                                                <dt>"更新"</dt>
                                                <dd>{article.updated_at.clone()}</dd>
                                            </div>
                                        </dl>
                                        <TagList tags=article.tags.clone()/>
                                    </header>
                                    <div class="detail-layout">
                                        <aside class="detail-rail" aria-label="文章导航">
                                            <A href="/articles" attr:class="back-link">
                                                "← 返回文章列表"
                                            </A>
                                        </aside>
                                        <div class="detail-body">
                                            <MarkdownBody html=article.body_html/>
                                        </div>
                                    </div>
                                </article>
                            }
                                .into_any()
                        }
                        Ok(None) => view! { <NotFound/> }.into_any(),
                        Err(_) => view! { <ErrorState message="文章加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}
