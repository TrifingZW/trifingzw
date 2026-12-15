use leptos::prelude::*;

/// 空集合提示
#[component]
pub fn EmptyState(
    /// 提示文案
    #[prop(into)]
    message: String,
) -> impl IntoView {
    view! { <p class="empty-state">{message}</p> }
}
