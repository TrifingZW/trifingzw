use leptos::prelude::*;
use ui::Button;

use crate::components::CurrentUserBadge;

/// 首页
#[component]
pub fn HomePage() -> impl IntoView {
    let count = RwSignal::new(0);

    view! {
        <h1>"TrifingZW"</h1>
        <p>"个人网站"</p>
        <Button on_click=Callback::new(move |_| *count.write() += 1)>"点击次数：" {count}</Button>
        <CurrentUserBadge/>
    }
}
