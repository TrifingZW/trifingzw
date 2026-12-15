use api::console::{
    ConsoleItemSummary, console_delete_article, console_delete_doc, console_delete_open_source,
    console_delete_portfolio, console_list_articles, console_list_docs, console_list_open_source,
    console_list_portfolio,
};
use leptos::{prelude::*, task::spawn_local};
use leptos_meta::Title;
use leptos_router::components::A;
use ui::EmptyState;

use crate::components::ErrorState;

/// 文章管理列表页
#[component]
pub fn ConsoleArticleListPage() -> impl IntoView {
    view! { <ConsoleListPage kind=ConsoleKind::Articles/> }
}

/// 文档管理列表页
#[component]
pub fn ConsoleDocListPage() -> impl IntoView {
    view! { <ConsoleListPage kind=ConsoleKind::Docs/> }
}

/// 作品管理列表页
#[component]
pub fn ConsolePortfolioListPage() -> impl IntoView {
    view! { <ConsoleListPage kind=ConsoleKind::Portfolio/> }
}

/// 开源项目管理列表页
#[component]
pub fn ConsoleOpenSourceListPage() -> impl IntoView {
    view! { <ConsoleListPage kind=ConsoleKind::OpenSource/> }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConsoleKind {
    Articles,
    Docs,
    Portfolio,
    OpenSource,
}

impl ConsoleKind {
    fn label(self) -> &'static str {
        match self {
            Self::Articles => "文章",
            Self::Docs => "文档",
            Self::Portfolio => "作品",
            Self::OpenSource => "开源项目",
        }
    }

    fn kicker(self) -> &'static str {
        match self {
            Self::Articles => "ARTICLES",
            Self::Docs => "DOCS",
            Self::Portfolio => "PORTFOLIO",
            Self::OpenSource => "OPEN SOURCE",
        }
    }

    fn edit_prefix(self) -> &'static str {
        match self {
            Self::Articles => "/console/articles",
            Self::Docs => "/console/docs",
            Self::Portfolio => "/console/portfolio",
            Self::OpenSource => "/console/open-source",
        }
    }

    fn public_prefix(self) -> &'static str {
        match self {
            Self::Articles => "/articles",
            Self::Docs => "/docs",
            Self::Portfolio => "/portfolio",
            Self::OpenSource => "/open-source",
        }
    }

    async fn load(self) -> Result<Vec<ConsoleItemSummary>, ServerFnError> {
        match self {
            Self::Articles => console_list_articles().await,
            Self::Docs => console_list_docs().await,
            Self::Portfolio => console_list_portfolio().await,
            Self::OpenSource => console_list_open_source().await,
        }
    }

    async fn delete(self, id: i64) -> Result<(), ServerFnError> {
        match self {
            Self::Articles => console_delete_article(id).await,
            Self::Docs => console_delete_doc(id).await,
            Self::Portfolio => console_delete_portfolio(id).await,
            Self::OpenSource => console_delete_open_source(id).await,
        }
    }
}

#[component]
fn ConsoleListPage(
    /// 内容类型
    kind: ConsoleKind,
) -> impl IntoView {
    let reload = RwSignal::new(0usize);
    let pending = RwSignal::new(Option::<i64>::None);
    let error = RwSignal::new(Option::<String>::None);
    let items = Resource::new(move || reload.get(), move |_| kind.load());
    let new_href = format!("{}/new", kind.edit_prefix());
    let edit_prefix = kind.edit_prefix().to_string();
    let public_prefix = kind.public_prefix().to_string();

    view! {
        <Title text=format!("{}管理 | 控制台 | TrifingZW", kind.label())/>
        <header class="console-page-header">
            <div>
                <p class="page-kicker">{format!("CONSOLE / {}", kind.kicker())}</p>
                <h1 class="console-page-title">{format!("{}管理", kind.label())}</h1>
            </div>
            <A href=new_href attr:class="ui-button">"新建"</A>
        </header>
        {move || {
            error
                .get()
                .map(|message| view! { <p class="form-error" role="alert">{message}</p> })
        }}
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                let edit_prefix = edit_prefix.clone();
                let public_prefix = public_prefix.clone();
                Suspend::new(async move {
                    match items.await {
                        Ok(list) if list.is_empty() => {
                            view! { <EmptyState message="暂无内容"/> }.into_any()
                        }
                        Ok(list) => {
                            view! {
                                <div class="console-table">
                                    <div class="console-table-head">
                                        <span>"标题"</span>
                                        <span>"状态"</span>
                                        <span>"更新"</span>
                                        <span>"操作"</span>
                                    </div>
                                    {list
                                        .into_iter()
                                        .map(|item| {
                                            let id = item.id;
                                            let title = item.title;
                                            let slug = item.slug.clone();
                                            let status = item.status;
                                            let updated_at = item.updated_at;
                                            let status_label = match status.as_str() {
                                                "published" => "已发布",
                                                "scheduled" => "定时",
                                                _ => "草稿",
                                            };
                                            let status_class =
                                                format!("status-badge status-{status}");
                                            let edit_href = format!("{edit_prefix}/{id}");
                                            let public_href = format!("{public_prefix}/{slug}");
                                            let is_published = status == "published";
                                            view! {
                                                <div class="console-table-row">
                                                    <div class="console-cell-main">
                                                        <span class="console-item-title">{title}</span>
                                                        <span class="console-item-slug">{slug}</span>
                                                    </div>
                                                    <div>
                                                        <span class=status_class>{status_label}</span>
                                                    </div>
                                                    <div class="console-cell-muted">{updated_at}</div>
                                                    <div class="console-actions">
                                                        <A href=edit_href attr:class="console-action">
                                                            "编辑"
                                                        </A>
                                                        {is_published
                                                            .then(|| {
                                                                view! {
                                                                    <A
                                                                        href=public_href
                                                                        attr:class="console-action"
                                                                    >
                                                                        "查看"
                                                                    </A>
                                                                }
                                                            })}
                                                        {move || {
                                                            if pending.get() == Some(id) {
                                                                view! {
                                                                    <button
                                                                        class="console-action console-action-danger"
                                                                        type="button"
                                                                        on:click=move |_| {
                                                                            let reload = reload;
                                                                            let pending = pending;
                                                                            let error = error;
                                                                            spawn_local(async move {
                                                                                pending.set(None);
                                                                                error.set(None);
                                                                                match kind.delete(id).await {
                                                                                    Ok(()) => reload.update(|n| *n += 1),
                                                                                    Err(_) => error.set(Some("删除失败".to_string())),
                                                                                }
                                                                            });
                                                                        }
                                                                    >
                                                                        "确认删除"
                                                                    </button>
                                                                    <button
                                                                        class="console-action"
                                                                        type="button"
                                                                        on:click=move |_| pending.set(None)
                                                                    >
                                                                        "取消"
                                                                    </button>
                                                                }
                                                                    .into_any()
                                                            } else {
                                                                view! {
                                                                    <button
                                                                        class="console-action console-action-danger"
                                                                        type="button"
                                                                        on:click=move |_| pending.set(Some(id))
                                                                    >
                                                                        "删除"
                                                                    </button>
                                                                }
                                                                    .into_any()
                                                            }
                                                        }}
                                                    </div>
                                                </div>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }
                        Err(_) => view! { <ErrorState message="列表加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}
