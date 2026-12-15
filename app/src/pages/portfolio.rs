use api::content::{get_portfolio, list_portfolio};
use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::{components::A, hooks::use_params_map};
use ui::{EmptyState, ExternalLink};

use crate::{
    components::{ErrorState, MarkdownBody, PageHeader, TagList},
    pages::NotFound,
};

/// 作品集列表页
#[component]
pub fn PortfolioListPage() -> impl IntoView {
    let items = Resource::new(|| (), |_| list_portfolio());

    view! {
        <Title text="作品集 | TrifingZW"/>
        <Meta name="description" content="TrifingZW 的作品集。"/>
        <PageHeader kicker="PORTFOLIO / 作品集" title="作品集" summary="完成的项目、实验与作品。"/>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match items.await {
                        Ok(items) if items.is_empty() => {
                            view! { <EmptyState message="暂无作品"/> }.into_any()
                        }
                        Ok(items) => {
                            view! {
                                <div class="content-list">
                                    {items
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
                                                        <span class="content-row-title">
                                                            {item.title}
                                                        </span>
                                                        <span class="content-row-summary">
                                                            {item.summary}
                                                        </span>
                                                        <span class="content-row-tags">
                                                            {item.tags.join(" / ")}
                                                        </span>
                                                    </span>
                                                    <span class="content-row-meta">
                                                        {item.published_at}
                                                    </span>
                                                </A>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }
                        Err(_) => view! { <ErrorState message="作品加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

/// 作品详情页
#[component]
pub fn PortfolioDetailPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let item = Resource::new(slug, get_portfolio);

    view! {
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match item.await {
                        Ok(Some(item)) => {
                            view! {
                                <Title text=format!("{} | 作品集 | TrifingZW", item.title)/>
                                <Meta name="description" content=item.summary.clone()/>
                                <article class="detail-page">
                                    <header class="page-header detail-header">
                                        <div class="page-header-plane" aria-hidden="true"></div>
                                        <p class="page-kicker">"PORTFOLIO / 作品"</p>
                                        <h1 class="page-title">{item.title.clone()}</h1>
                                        <p class="page-summary">{item.summary.clone()}</p>
                                        <dl class="meta-list">
                                            {item
                                                .period
                                                .clone()
                                                .map(|period| {
                                                    view! {
                                                        <div class="meta-item">
                                                            <dt>"时间"</dt>
                                                            <dd>{period}</dd>
                                                        </div>
                                                    }
                                                })}
                                            <div class="meta-item">
                                                <dt>"发布"</dt>
                                                <dd>{item.published_at.clone()}</dd>
                                            </div>
                                            <div class="meta-item">
                                                <dt>"更新"</dt>
                                                <dd>{item.updated_at.clone()}</dd>
                                            </div>
                                        </dl>
                                        <TagList tags=item.tags.clone()/>
                                    </header>
                                    <div class="detail-layout">
                                        <aside class="detail-rail" aria-label="作品信息">
                                            <A href="/portfolio" attr:class="back-link">
                                                "← 返回作品集"
                                            </A>
                                            <div class="rail-links">
                                                {item
                                                    .links
                                                    .clone()
                                                    .into_iter()
                                                    .map(|link| {
                                                        view! {
                                                            <ExternalLink href=link.url>
                                                                {link.label}
                                                            </ExternalLink>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </aside>
                                        <div class="detail-body">
                                            <MarkdownBody html=item.body_html/>
                                        </div>
                                    </div>
                                </article>
                            }
                                .into_any()
                        }
                        Ok(None) => view! { <NotFound/> }.into_any(),
                        Err(_) => view! { <ErrorState message="作品加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}
