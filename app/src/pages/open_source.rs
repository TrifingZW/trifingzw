use api::content::{get_open_source, list_open_source};
use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::{components::A, hooks::use_params_map};
use ui::{EmptyState, ExternalLink};

use crate::{
    components::{ErrorState, MarkdownBody, PageHeader, TagList},
    pages::NotFound,
};

/// 开源项目列表页
#[component]
pub fn OpenSourceListPage() -> impl IntoView {
    let projects = Resource::new(|| (), |_| list_open_source());

    view! {
        <Title text="开源项目 | TrifingZW"/>
        <Meta name="description" content="TrifingZW 的开源项目。"/>
        <PageHeader kicker="OPEN SOURCE / 开源" title="开源项目" summary="公开维护和参与的项目。"/>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match projects.await {
                        Ok(projects) if projects.is_empty() => {
                            view! { <EmptyState message="暂无开源项目"/> }.into_any()
                        }
                        Ok(projects) => {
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
                                                        <span class="content-row-title">
                                                            {project.name}
                                                        </span>
                                                        <span class="content-row-summary">
                                                            {project.summary}
                                                        </span>
                                                        <span class="content-row-tags">
                                                            {project.tags.join(" / ")}
                                                        </span>
                                                    </span>
                                                    <span class="content-row-meta">
                                                        {project.published_at}
                                                    </span>
                                                </A>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }
                        Err(_) => view! { <ErrorState message="开源项目加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

/// 开源项目详情页
#[component]
pub fn OpenSourceDetailPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let project = Resource::new(slug, get_open_source);

    view! {
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match project.await {
                        Ok(Some(project)) => {
                            view! {
                                <Title text=format!("{} | 开源项目 | TrifingZW", project.name)/>
                                <Meta name="description" content=project.summary.clone()/>
                                <article class="detail-page">
                                    <header class="page-header detail-header">
                                        <div class="page-header-plane" aria-hidden="true"></div>
                                        <p class="page-kicker">"OPEN SOURCE / 项目"</p>
                                        <h1 class="page-title">{project.name.clone()}</h1>
                                        <p class="page-summary">{project.summary.clone()}</p>
                                        <dl class="meta-list">
                                            {project
                                                .language
                                                .clone()
                                                .map(|language| {
                                                    view! {
                                                        <div class="meta-item">
                                                            <dt>"语言"</dt>
                                                            <dd>{language}</dd>
                                                        </div>
                                                    }
                                                })}
                                            {project
                                                .license
                                                .clone()
                                                .map(|license| {
                                                    view! {
                                                        <div class="meta-item">
                                                            <dt>"许可证"</dt>
                                                            <dd>{license}</dd>
                                                        </div>
                                                    }
                                                })}
                                            <div class="meta-item">
                                                <dt>"状态"</dt>
                                                <dd>
                                                    {if project.archived { "已归档" } else { "活跃" }}
                                                </dd>
                                            </div>
                                            <div class="meta-item">
                                                <dt>"发布"</dt>
                                                <dd>{project.published_at.clone()}</dd>
                                            </div>
                                            <div class="meta-item">
                                                <dt>"更新"</dt>
                                                <dd>{project.updated_at.clone()}</dd>
                                            </div>
                                        </dl>
                                        <TagList tags=project.tags.clone()/>
                                    </header>
                                    <div class="detail-layout">
                                        <aside class="detail-rail" aria-label="项目链接">
                                            <A href="/open-source" attr:class="back-link">
                                                "← 返回开源项目"
                                            </A>
                                            <div class="rail-links">
                                                <ExternalLink href=project.repo_url.clone()>
                                                    "查看仓库"
                                                </ExternalLink>
                                                {project
                                                    .homepage_url
                                                    .clone()
                                                    .map(|url| {
                                                        view! {
                                                            <ExternalLink href=url>
                                                                "项目主页"
                                                            </ExternalLink>
                                                        }
                                                    })}
                                            </div>
                                        </aside>
                                        <div class="detail-body">
                                            <MarkdownBody html=project.body_html/>
                                        </div>
                                    </div>
                                </article>
                            }
                                .into_any()
                        }
                        Ok(None) => view! { <NotFound/> }.into_any(),
                        Err(_) => view! { <ErrorState message="开源项目加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}
