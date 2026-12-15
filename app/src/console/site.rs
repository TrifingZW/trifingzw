use api::{
    console::{SiteProfileInput, console_get_site_profile, console_save_site_profile},
    content::{ExternalLinkDto, SiteProfileDto},
};
use leptos::{prelude::*, task::spawn_local};
use leptos_meta::Title;

use super::{
    error_text,
    fields::{TextAreaField, TextField},
};
use crate::components::ErrorState;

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

/// 站点资料编辑页
#[component]
pub fn ConsoleSitePage() -> impl IntoView {
    let profile = Resource::new(|| (), |_| console_get_site_profile());

    view! {
        <Title text="站点资料 | 控制台 | TrifingZW"/>
        <header class="console-page-header">
            <div>
                <p class="page-kicker">"CONSOLE / SITE PROFILE"</p>
                <h1 class="console-page-title">"站点资料"</h1>
            </div>
        </header>
        <Suspense fallback=|| view! { <p class="loading">"加载中…"</p> }>
            {move || {
                Suspend::new(async move {
                    match profile.await {
                        Ok(profile) => view! { <SiteProfileForm initial=profile/> }.into_any(),
                        Err(_) => view! { <ErrorState message="站点资料加载失败"/> }.into_any(),
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn SiteProfileForm(
    /// 初始资料
    initial: SiteProfileDto,
) -> impl IntoView {
    let name = RwSignal::new(initial.name);
    let headline = RwSignal::new(initial.headline);
    let bio = RwSignal::new(initial.bio);
    let links = RwSignal::new(format_links(&initial.links));
    let message = RwSignal::new(Option::<String>::None);
    let error = RwSignal::new(Option::<String>::None);
    let pending = RwSignal::new(false);

    let do_save = move || {
        if pending.get_untracked() {
            return;
        }

        let input = SiteProfileInput {
            name: name.get_untracked(),
            headline: headline.get_untracked(),
            bio: bio.get_untracked(),
            links: parse_links(&links.get_untracked()),
        };
        pending.set(true);
        error.set(None);
        message.set(None);
        spawn_local(async move {
            let result = console_save_site_profile(input).await;
            pending.set(false);
            match result {
                Ok(saved) => {
                    name.set(saved.name);
                    headline.set(saved.headline);
                    bio.set(saved.bio);
                    links.set(format_links(&saved.links));
                    message.set(Some("已保存".to_string()));
                }
                Err(err) => error.set(Some(format!("保存失败：{}", error_text(err)))),
            }
        });
    };

    let save_form = do_save;

    view! {
        <form
            class="console-form console-editor"
            on:submit=move |ev| {
                ev.prevent_default();
                save_form();
            }
        >
            <div class="console-editor-layout">
                <div class="console-editor-main">
                    <TextField label="站点名称" value=name required=true/>
                    <TextField label="一句话定位" value=headline required=true/>
                    <TextAreaField label="简介" value=bio rows=8/>
                </div>
                <aside class="console-editor-side">
                    <TextAreaField
                        label="外部链接"
                        value=links
                        rows=5
                        hint="每行一个：名称 | https://example.com"
                    />
                    <div class="editor-actions">
                        <button class="ui-button" type="submit" disabled=move || pending.get()>
                            {move || if pending.get() { "保存中…" } else { "保存" }}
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
                </aside>
            </div>
        </form>
    }
}
