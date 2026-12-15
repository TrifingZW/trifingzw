use leptos::prelude::*;

/// 带编号的栏目标题
#[component]
pub fn SectionHeader(
    /// 栏目标号
    #[prop(into)]
    index: String,
    /// 栏目名称
    #[prop(into)]
    title: String,
    /// 辅助说明
    #[prop(optional, into)]
    note: Option<String>,
) -> impl IntoView {
    view! {
        <header class="section-header">
            <span class="section-index">{index}</span>
            <h2 class="section-title">{title}</h2>
            {note.map(|note| view! { <span class="section-note">{note}</span> })}
        </header>
    }
}
