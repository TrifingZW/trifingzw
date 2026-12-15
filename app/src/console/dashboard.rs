use api::console::{ConsoleCounts, ConsoleOverview, console_dashboard};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

use crate::components::ErrorState;

/// 控制台概览页
#[component]
pub fn ConsoleDashboardPage() -> impl IntoView {
    let overview = Resource::new(|| (), |_| console_dashboard());

    view! {
        <Title text="控制台 | TrifingZW"/>
        <header class="console-page-header">
            <div>
                <p class="page-kicker">"CONSOLE / 概览"</p>
                <h1 class="console-page-title">"控制台"</h1>
            </div>
        </header>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match overview.await {
                        Ok(data) => view! { <DashboardView data=data/> }.into_any(),
                        Err(_) => view! { <ErrorState message="概览加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn DashboardView(
    /// 概览数据
    data: ConsoleOverview,
) -> impl IntoView {
    let stats = [
        ("01", "文章", "/console/articles", data.articles),
        ("02", "文档", "/console/docs", data.docs),
        ("03", "作品", "/console/portfolio", data.portfolio),
        ("04", "开源", "/console/open-source", data.projects),
    ];

    view! {
        <section class="console-stats" aria-label="内容统计">
            {stats
                .into_iter()
                .map(|(index, label, href, counts)| {
                    view! { <StatBlock index=index label=label href=href counts=counts/> }
                })
                .collect_view()}
        </section>

        <section class="console-panel">
            <header class="console-panel-head">
                <h2 class="console-panel-title">"最近更新"</h2>
                <span class="section-note">"RECENT ACTIVITY"</span>
            </header>
            {if data.recent.is_empty() {
                view! { <p class="empty-state">"暂无内容"</p> }.into_any()
            } else {
                view! {
                    <div class="console-table">
                        {data
                            .recent
                            .into_iter()
                            .map(|item| {
                                let kind_label = match item.kind.as_str() {
                                    "articles" => "文章",
                                    "docs" => "文档",
                                    "portfolio" => "作品",
                                    _ => "开源",
                                };
                                let status_label = match item.status.as_str() {
                                    "published" => "已发布",
                                    "scheduled" => "定时",
                                    _ => "草稿",
                                };
                                let status_class = format!("status-badge status-{}", item.status);
                                let href = format!("/console/{}/{}", item.kind, item.id);
                                view! {
                                    <div class="console-table-row console-recent-row">
                                        <div class="console-cell-main">
                                            <span class="console-item-title">{item.title}</span>
                                            <span class="console-item-slug">{kind_label}</span>
                                        </div>
                                        <div><span class=status_class>{status_label}</span></div>
                                        <div class="console-cell-muted">{item.updated_at}</div>
                                        <div class="console-actions">
                                            <A href=href attr:class="console-action">"编辑"</A>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            }}
        </section>
    }
}

#[component]
fn StatBlock(
    /// 编号
    #[prop(into)]
    index: String,
    /// 类型名称
    #[prop(into)]
    label: String,
    /// 列表地址
    #[prop(into)]
    href: String,
    /// 统计
    counts: ConsoleCounts,
) -> impl IntoView {
    let new_href = format!("{href}/new");

    view! {
        <article class="console-stat">
            <div class="console-stat-head">
                <span class="console-stat-index">{index}</span>
                <h2>{label}</h2>
            </div>
            <p class="console-stat-total">{counts.total}</p>
            <dl class="console-stat-meta">
                <div>
                    <dt>"已发布"</dt>
                    <dd>{counts.published}</dd>
                </div>
                <div>
                    <dt>"草稿"</dt>
                    <dd>{counts.draft}</dd>
                </div>
                <div>
                    <dt>"定时"</dt>
                    <dd>{counts.scheduled}</dd>
                </div>
            </dl>
            <div class="console-stat-actions">
                <A href=href attr:class="console-action">"管理"</A>
                <A href=new_href attr:class="console-action">"新建"</A>
            </div>
        </article>
    }
}
