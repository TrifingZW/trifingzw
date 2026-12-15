use api::content::{get_doc, list_docs};
use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::{components::A, hooks::use_params_map};
use ui::{EmptyState, SectionHeader};

use crate::{
    components::{ErrorState, MarkdownBody, PageHeader, TagList},
    pages::NotFound,
};

/// 文档总览页
#[component]
pub fn DocIndexPage() -> impl IntoView {
    let docs = Resource::new(|| (), |_| list_docs());

    view! {
        <Title text="文档 | TrifingZW"/>
        <Meta name="description" content="TrifingZW 的文档与手册。"/>
        <PageHeader kicker="DOCS / 文档" title="文档" summary="整理工具、流程与实践记录。"/>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match docs.await {
                        Ok(sections) if sections.is_empty() => {
                            view! { <EmptyState message="暂无文档"/> }.into_any()
                        }
                        Ok(sections) => {
                            view! {
                                <div class="doc-sections">
                                    {sections
                                        .into_iter()
                                        .enumerate()
                                        .map(|(section_index, section)| {
                                            let index = format!("{:02}", section_index + 1);
                                            view! {
                                                <section class="doc-section">
                                                    <SectionHeader
                                                        index=index
                                                        title=section.title
                                                        note="DOCUMENTATION"
                                                    />
                                                    <div class="content-list">
                                                        {section
                                                            .docs
                                                            .into_iter()
                                                            .map(|doc| {
                                                                view! {
                                                                    <A
                                                                        href=format!("/docs/{}", doc.slug)
                                                                        attr:class="content-row"
                                                                    >
                                                                        <span class="content-row-index">
                                                                            {format!("{:02}", doc.order)}
                                                                        </span>
                                                                        <span class="content-row-main">
                                                                            <span class="content-row-title">
                                                                                {doc.title}
                                                                            </span>
                                                                            <span class="content-row-summary">
                                                                                {doc.summary}
                                                                            </span>
                                                                        </span>
                                                                        <span class="content-row-meta">
                                                                            {doc.updated_at}
                                                                        </span>
                                                                    </A>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                </section>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }
                        Err(_) => view! { <ErrorState message="文档加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

/// 文档详情页
#[component]
pub fn DocDetailPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let doc = Resource::new(slug, get_doc);

    view! {
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match doc.await {
                        Ok(Some(page)) => {
                            view! {
                                <Title text=format!("{} | 文档 | TrifingZW", page.doc.title)/>
                                <Meta name="description" content=page.doc.summary.clone()/>
                                <div class="docs-layout">
                                    <aside class="docs-nav" aria-label="文档目录">
                                        {page
                                            .sections
                                            .into_iter()
                                            .map(|section| {
                                                view! {
                                                    <div class="docs-nav-section">
                                                        <p class="docs-nav-title">{section.title}</p>
                                                        <ul class="docs-nav-list">
                                                            {section
                                                                .docs
                                                                .into_iter()
                                                                .map(|item| {
                                                                    view! {
                                                                        <li>
                                                                            <A href=format!("/docs/{}", item.slug)>
                                                                                {item.title}
                                                                            </A>
                                                                        </li>
                                                                    }
                                                                })
                                                                .collect_view()}
                                                        </ul>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </aside>
                                    <article class="docs-content">
                                        <header class="page-header detail-header">
                                            <p class="page-kicker">
                                                {format!("DOCS / {}", page.doc.section)}
                                            </p>
                                            <h1 class="page-title">{page.doc.title.clone()}</h1>
                                            <p class="page-summary">{page.doc.summary.clone()}</p>
                                            <dl class="meta-list">
                                                <div class="meta-item">
                                                    <dt>"更新"</dt>
                                                    <dd>{page.doc.updated_at.clone()}</dd>
                                                </div>
                                            </dl>
                                            <TagList tags=page.doc.tags.clone()/>
                                        </header>
                                        <MarkdownBody html=page.doc.body_html/>
                                        <nav class="doc-pager" aria-label="文档翻页">
                                            {page
                                                .prev
                                                .map(|prev| {
                                                    view! {
                                                        <A
                                                            href=format!("/docs/{}", prev.slug)
                                                            attr:class="doc-pager-link doc-pager-prev"
                                                        >
                                                            <span>"上一篇"</span>
                                                            <strong>{prev.title}</strong>
                                                        </A>
                                                    }
                                                })}
                                            {page
                                                .next
                                                .map(|next| {
                                                    view! {
                                                        <A
                                                            href=format!("/docs/{}", next.slug)
                                                            attr:class="doc-pager-link doc-pager-next"
                                                        >
                                                            <span>"下一篇"</span>
                                                            <strong>{next.title}</strong>
                                                        </A>
                                                    }
                                                })}
                                        </nav>
                                    </article>
                                </div>
                            }
                                .into_any()
                        }
                        Ok(None) => view! { <NotFound/> }.into_any(),
                        Err(_) => view! { <ErrorState message="文档加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}
