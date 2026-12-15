use api::console::{
    DocAdmin, DocInput, console_create_doc, console_delete_doc, console_get_doc,
    console_preview_markdown, console_update_doc,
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
    fields::{TextAreaField, TextField},
};
use crate::components::{ErrorState, MarkdownBody};

fn empty_doc() -> DocAdmin {
    DocAdmin {
        id: 0,
        slug: String::new(),
        title: String::new(),
        summary: String::new(),
        body: String::new(),
        tags: Vec::new(),
        section: String::new(),
        section_order: 0,
        order: 0,
        published_at: None,
        updated_at: String::new(),
    }
}

/// 文档编辑页
#[component]
pub fn ConsoleDocEditorPage() -> impl IntoView {
    let params = use_params_map();
    let raw_id = move || params.read().get("id");
    let data = Resource::new(raw_id, |raw| async move {
        match raw {
            Some(raw) => match raw.parse::<i64>() {
                Ok(id) => console_get_doc(id).await,
                Err(_) => Ok(None),
            },
            None => Ok(None),
        }
    });
    let is_new = move || params.read().get("id").is_none();

    view! {
        <Title text="文档编辑 | 控制台 | TrifingZW"/>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    let new = is_new();
                    match data.await {
                        Ok(Some(item)) => view! { <DocEditorForm initial=item/> }.into_any(),
                        Ok(None) if new => {
                            view! { <DocEditorForm initial=empty_doc()/> }.into_any()
                        }
                        Ok(None) => view! { <ErrorState message="文档不存在"/> }.into_any(),
                        Err(_) => view! { <ErrorState message="文档加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn DocEditorForm(
    /// 初始数据
    initial: DocAdmin,
) -> impl IntoView {
    let editing_id = initial.id;
    let is_new = editing_id == 0;
    let slug = RwSignal::new(initial.slug);
    let title_value = RwSignal::new(initial.title);
    let summary = RwSignal::new(initial.summary);
    let body = RwSignal::new(initial.body);
    let tags = RwSignal::new(initial.tags.join(", "));
    let section = RwSignal::new(initial.section);
    let section_order = RwSignal::new(initial.section_order.to_string());
    let order = RwSignal::new(initial.order.to_string());
    let published_at = RwSignal::new(initial.published_at.unwrap_or_default());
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

        let parsed_section_order = match section_order.get_untracked().trim().parse::<i32>() {
            Ok(value) => value,
            Err(_) => {
                error.set(Some("分组排序必须为整数".to_string()));
                return;
            }
        };
        let parsed_order = match order.get_untracked().trim().parse::<i32>() {
            Ok(value) => value,
            Err(_) => {
                error.set(Some("排序值必须为整数".to_string()));
                return;
            }
        };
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
        let input = DocInput {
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
            section: section.get_untracked(),
            section_order: parsed_section_order,
            order: parsed_order,
            published_at: published,
        };

        pending.set(true);
        error.set(None);
        message.set(None);

        spawn_local(async move {
            let result = if editing_id == 0 {
                console_create_doc(input).await
            } else {
                console_update_doc(editing_id, input).await
            };
            pending.set(false);
            match result {
                Ok(saved) => {
                    if editing_id == 0 {
                        let _ =
                            window().location().set_href(&format!("/console/docs/{}", saved.id));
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
                <p class="page-kicker">"CONSOLE / DOC EDITOR"</p>
                <h1 class="console-page-title">
                    {if is_new { "新建文档" } else { "编辑文档" }}
                </h1>
            </div>
            <A href="/console/docs" attr:class="console-action">"← 返回列表"</A>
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
                    <TextField label="分组" value=section required=true/>
                    <TextField label="分组排序" value=section_order input_type="number"/>
                    <TextField label="组内排序" value=order input_type="number"/>
                    <TextField label="标签" value=tags hint="多个标签用英文逗号分隔"/>
                    <TextField
                        label="发布时间（UTC）"
                        value=published_at
                        input_type="datetime-local"
                        hint="留空表示草稿，未来时间表示定时发布"
                    />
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
                                                            match console_delete_doc(editing_id).await {
                                                                Ok(()) => navigate_delete(
                                                                    "/console/docs",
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
                                                    "删除文档"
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
