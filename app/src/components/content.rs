use leptos::prelude::*;
use ui::Tag;

/// 页面标题区
#[component]
pub fn PageHeader(
    /// 英文分类或编号
    #[prop(into)]
    kicker: String,
    /// 标题
    #[prop(into)]
    title: String,
    /// 摘要
    #[prop(into)]
    summary: String,
) -> impl IntoView {
    view! {
        <header class="page-header">
            <div class="page-header-plane" aria-hidden="true"></div>
            <p class="page-kicker">{kicker}</p>
            <h1 class="page-title">{title}</h1>
            <p class="page-summary">{summary}</p>
        </header>
    }
}

/// 标签列表
#[component]
pub fn TagList(
    /// 标签集合
    #[prop(into)]
    tags: Vec<String>,
) -> impl IntoView {
    view! {
        <ul class="tag-list">
            {tags.into_iter().map(|tag| view! { <li><Tag label=tag/></li> }).collect_view()}
        </ul>
    }
}

/// 渲染服务端生成的 Markdown HTML
#[component]
pub fn MarkdownBody(
    /// 已清理的 HTML
    #[prop(into)]
    html: String,
) -> impl IntoView {
    view! { <div class="markdown-body" inner_html=html></div> }
}

/// 错误提示
#[component]
pub fn ErrorState(
    /// 提示文案
    #[prop(into)]
    message: String,
) -> impl IntoView {
    view! { <p class="error-text" role="alert">{message}</p> }
}
