use api::{
    console::{
        PortfolioAdmin, PortfolioInput, console_create_portfolio, console_delete_portfolio,
        console_get_portfolio, console_preview_markdown, console_update_portfolio,
    },
    content::ExternalLinkDto,
};
use leptos::{prelude::*, task::spawn_local};
use leptos_meta::Title;
use leptos_router::{
    NavigateOptions,
    components::A,
    hooks::{use_navigate, use_params_map},
};

use super::{
    error_text,
    fields::{CheckboxField, TextAreaField, TextField},
};
use crate::components::{ErrorState, MarkdownBody};

fn empty_portfolio() -> PortfolioAdmin {
    PortfolioAdmin {
        id: 0,
        slug: String::new(),
        title: String::new(),
        summary: String::new(),
        body: String::new(),
        tags: Vec::new(),
        period: None,
        links: Vec::new(),
        published_at: None,
        updated_at: String::new(),
        featured: false,
        order: 0,
    }
}

fn format_links(links: &[ExternalLinkDto]) -> String {
    links.iter().map(|link| format!("{} | {}", link.label, link.url)).collect::<Vec<_>>().join("\n")
}

fn parse_links(raw: &str) -> Vec<ExternalLinkDto> {
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| match line.split_once('|') {
            Some((label, url)) => ExternalLinkDto {
                label: label.trim().to_string(),
                url: url.trim().to_string(),
            },
            None => ExternalLinkDto {
                label: line.to_string(),
                url: String::new(),
            },
        })
        .collect()
}

/// 作品编辑页
#[component]
pub fn ConsolePortfolioEditorPage() -> impl IntoView {
    let params = use_params_map();
    let raw_id = move || params.read().get("id");
    let data = Resource::new(raw_id, |raw| async move {
        match raw {
            Some(raw) => match raw.parse::<i64>() {
                Ok(id) => console_get_portfolio(id).await,
                Err(_) => Ok(None),
            },
            None => Ok(None),
        }
    });
    let is_new = move || params.read().get("id").is_none();

    view! {
        <Title text="作品编辑 | 控制台 | TrifingZW"/>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    let new = is_new();
                    match data.await {
                        Ok(Some(item)) => {
                            view! { <PortfolioEditorForm initial=item/> }.into_any()
                        }
                        Ok(None) if new => {
                            view! { <PortfolioEditorForm initial=empty_portfolio()/> }.into_any()
                        }
                        Ok(None) => view! { <ErrorState message="作品不存在"/> }.into_any(),
                        Err(_) => view! { <ErrorState message="作品加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn PortfolioEditorForm(
    /// 初始数据
    initial: PortfolioAdmin,
) -> impl IntoView {
    let editing_id = initial.id;
    let is_new = editing_id == 0;
    let slug = RwSignal::new(initial.slug);
    let title_value = RwSignal::new(initial.title);
    let summary = RwSignal::new(initial.summary);
    let body = RwSignal::new(initial.body);
    let tags = RwSignal::new(initial.tags.join(", "));
    let period = RwSignal::new(initial.period.unwrap_or_default());
    let links = RwSignal::new(format_links(&initial.links));
    let published_at = RwSignal::new(initial.published_at.unwrap_or_default());
    let featured = RwSignal::new(initial.featured);
    let order = RwSignal::new(initial.order.to_string());
    let message = RwSignal::new(Option::<String>::None);
    let error = RwSignal::new(Option::<String>::None);
    let pending = RwSignal::new(false);
    let preview_html = RwSignal::new(Option::<String>::None);
    let delete_confirm = RwSignal::new(false);
    let navigate = use_navigate();

    let do_save = move |published_override: Option<Option<String>>| {
        if pending.get_untracked() {
            return;
        }

        let parsed_order = match order.get_untracked().trim().parse::<i32>() {
            Ok(value) => value,
            Err(_) => {
                error.set(Some("排序值必须为整数".to_string()));
                return;
            }
        };
        let period_value = period.get_untracked().trim().to_string();
        let published = match published_override {
            Some(value) => value,
            None => {
                let raw = published_at.get_untracked();
                let raw = raw.trim().to_string();
                if raw.is_empty() {
                    None
                } else {
                    Some(raw)
                }
            }
        };
        let input = PortfolioInput {
            slug: slug.get_untracked(),
            title: title_value.get_untracked(),
            summary: summary.get_untracked(),
            body: body.get_untracked(),
            tags: tags
                .get_untracked()
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(str::to_string)
                .collect(),
            period: (!period_value.is_empty()).then_some(period_value),
            links: parse_links(&links.get_untracked()),
            published_at: published,
            featured: featured.get_untracked(),
            order: parsed_order,
        };

        pending.set(true);
        error.set(None);
        message.set(None);

        spawn_local(async move {
            let result = if editing_id == 0 {
                console_create_portfolio(input).await
            } else {
                console_update_portfolio(editing_id, input).await
            };
            pending.set(false);
            match result {
                Ok(saved) => {
                    if editing_id == 0 {
                        let _ = window()
                            .location()
                            .set_href(&format!("/console/portfolio/{}", saved.id));
                    } else {
                        published_at.set(saved.published_at.unwrap_or_default());
                        message.set(Some("已保存".to_string()));
                    }
                }
                Err(err) => error.set(Some(format!("保存失败：{}", error_text(err)))),
            }
        });
    };

    let save_form = do_save;
    let save_publish = do_save;
    let save_unpublish = do_save;

    view! {
        <header class="console-page-header">
            <div>
                <p class="page-kicker">"CONSOLE / PORTFOLIO EDITOR"</p>
                <h1 class="console-page-title">
                    {if is_new { "新建作品" } else { "编辑作品" }}
                </h1>
            </div>
            <A href="/console/portfolio" attr:class="console-action">"← 返回列表"</A>
        </header>

        <form
            class="console-form console-editor"
            on:submit=move |ev| {
                ev.prevent_default();
                save_form(None);
            }
        >
            <div class="console-editor-layout">
                <div class="console-editor-main">
                    <TextField
                        label="Slug"
                        value=slug
                        required=true
                        hint="小写字母、数字和连字符"
                    />
                    <TextField label="标题" value=title_value required=true/>
                    <TextField label="摘要" value=summary required=true/>
                    <TextAreaField label="正文（Markdown）" value=body rows=20/>
                    <div class="editor-preview">
                        <button
                            class="console-action"
                            type="button"
                            on:click=move |_| {
                                let body = body.get_untracked();
                                spawn_local(async move {
                                    match console_preview_markdown(body).await {
                                        Ok(html) => preview_html.set(Some(html)),
                                        Err(err) => error
                                            .set(Some(format!("预览失败：{}", error_text(err)))),
                                    }
                                });
                            }
                        >
                            "渲染预览"
                        </button>
                        {move || {
                            preview_html
                                .get()
                                .map(|html| {
                                    view! {
                                        <div class="console-preview">
                                            <MarkdownBody html=html/>
                                        </div>
                                    }
                                })
                        }}
                    </div>
                </div>
                <aside class="console-editor-side">
                    <TextField label="时间描述" value=period hint="例如 2024 或 2023 - 2024"/>
                    <TextField label="标签" value=tags hint="多个标签用英文逗号分隔"/>
                    <TextAreaField
                        label="外部链接"
                        value=links
                        rows=5
                        hint="每行一个：名称 | https://example.com"
                    />
                    <TextField
                        label="发布时间（UTC）"
                        value=published_at
                        input_type="datetime-local"
                        hint="留空表示草稿，未来时间表示定时发布"
                    />
                    <TextField label="排序值" value=order input_type="number"/>
                    <CheckboxField label="主页精选" value=featured/>
                    <div class="editor-actions">
                        <button class="ui-button" type="submit" disabled=move || pending.get()>
                            {move || if pending.get() { "保存中…" } else { "保存" }}
                        </button>
                        <button
                            class="console-action"
                            type="button"
                            disabled=move || pending.get()
                            on:click=move |_| save_publish(Some(Some("now".to_string())))
                        >
                            "立即发布"
                        </button>
                        <button
                            class="console-action"
                            type="button"
                            disabled=move || pending.get()
                            on:click=move |_| save_unpublish(Some(None))
                        >
                            "取消发布"
                        </button>
                    </div>
                    {move || {
                        message
                            .get()
                            .map(|text| view! { <p class="form-success" role="status">{text}</p> })
                    }}
                    {move || {
                        error
                            .get()
                            .map(|text| view! { <p class="form-error" role="alert">{text}</p> })
                    }}
                    {(!is_new)
                        .then(|| {
                            let navigate_delete = navigate.clone();
                            view! {
                                <div class="editor-danger">
                                    {move || {
                                        if delete_confirm.get() {
                                            let navigate_delete = navigate_delete.clone();
                                            view! {
                                                <button
                                                    class="ui-button ui-button-danger"
                                                    type="button"
                                                    on:click=move |_| {
                                                        let navigate_delete = navigate_delete.clone();
                                                        spawn_local(async move {
                                                            match console_delete_portfolio(editing_id).await {
                                                                Ok(()) => navigate_delete(
                                                                    "/console/portfolio",
                                                                    NavigateOptions::default(),
                                                                ),
                                                                Err(err) => error.set(Some(format!(
                                                                    "删除失败：{}",
                                                                    error_text(err)
                                                                ))),
                                                            }
                                                        });
                                                    }
                                                >
                                                    "确认永久删除"
                                                </button>
                                                <button
                                                    class="console-action"
                                                    type="button"
                                                    on:click=move |_| delete_confirm.set(false)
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
                                                    on:click=move |_| delete_confirm.set(true)
                                                >
                                                    "删除作品"
                                                </button>
                                            }
                                                .into_any()
                                        }
                                    }}
                                </div>
                            }
                        })}
                </aside>
            </div>
        </form>
    }
}
