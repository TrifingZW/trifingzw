use api::{
    auth::{login, logout},
    user::{CurrentUser, get_current_user},
};
use leptos::{prelude::*, task::spawn_local};
use leptos_meta::Title;
use leptos_router::{NavigateOptions, components::A, hooks::use_navigate};

/// 控制台登录页
#[component]
pub fn ConsoleLoginPage() -> impl IntoView {
    view! {
        <Title text="登录 | 控制台 | TrifingZW"/>
        <div class="console-auth">
            <div class="console-auth-plane" aria-hidden="true"></div>
            <p class="page-kicker">"CONSOLE / LOGIN"</p>
            <h1 class="console-auth-title">"管理员登录"</h1>
            <ConsoleLoginForm/>
            <A href="/" attr:class="back-link">"← 返回主页"</A>
        </div>
    }
}

/// 控制台布局与访问守卫
#[component]
pub fn ConsoleLayout(children: ChildrenFn) -> impl IntoView {
    let session = Resource::new(|| (), |_| get_current_user());

    view! {
        <Suspense fallback=|| view! { <p class="loading">"验证会话…"</p> }>
            {move || {
                let children = children.clone();
                Suspend::new(async move {
                    match session.await {
                        Ok(CurrentUser { username, role }) if role == "admin" => {
                            view! { <ConsoleShell username=username>{children()}</ConsoleShell> }.into_any()
                        }
                        Ok(_) => view! { <ConsoleForbidden/> }.into_any(),
                        Err(_) => {
                            view! {
                                <div class="console-auth">
                                    <div class="console-auth-plane" aria-hidden="true"></div>
                                    <p class="page-kicker">"CONSOLE / LOGIN"</p>
                                    <h1 class="console-auth-title">"管理员登录"</h1>
                                    <ConsoleLoginForm/>
                                </div>
                            }
                                .into_any()
                        }
                    }
                })
            }}
        </Suspense>
    }
}

#[component]
fn ConsoleShell(
    /// 当前管理员用户名
    #[prop(into)]
    username: String,
    children: Children,
) -> impl IntoView {
    let navigate = use_navigate();
    let on_logout = move |_| {
        let navigate = navigate.clone();
        spawn_local(async move {
            if logout().await.is_ok() {
                navigate("/console/login", NavigateOptions::default());
            }
        });
    };

    view! {
        <div class="console-shell">
            <aside class="console-sidebar">
                <div class="console-brand">
                    <span class="brand-mark" aria-hidden="true">"T"</span>
                    <span>
                        <strong>"TRIFINGZW"</strong>
                        <small>"CONSOLE"</small>
                    </span>
                </div>
                <nav class="console-nav" aria-label="控制台导航">
                    <ul>
                        <li>
                            <A href="/console" exact=true>
                                <span class="nav-index">"01"</span>
                                "概览"
                            </A>
                        </li>
                        <li>
                            <A href="/console/articles">
                                <span class="nav-index">"02"</span>
                                "文章"
                            </A>
                        </li>
                        <li>
                            <A href="/console/docs">
                                <span class="nav-index">"03"</span>
                                "文档"
                            </A>
                        </li>
                        <li>
                            <A href="/console/portfolio">
                                <span class="nav-index">"04"</span>
                                "作品"
                            </A>
                        </li>
                        <li>
                            <A href="/console/open-source">
                                <span class="nav-index">"05"</span>
                                "开源"
                            </A>
                        </li>
                        <li>
                            <A href="/console/site">
                                <span class="nav-index">"06"</span>
                                "站点"
                            </A>
                        </li>
                    </ul>
                </nav>
                <div class="console-sidebar-footer">
                    <p class="console-user">{username}</p>
                    <A href="/" attr:class="console-sidebar-link">"查看站点"</A>
                    <button class="console-sidebar-link" type="button" on:click=on_logout>
                        "退出登录"
                    </button>
                </div>
            </aside>
            <div class="console-main">{children()}</div>
        </div>
    }
}

#[component]
fn ConsoleForbidden() -> impl IntoView {
    view! {
        <div class="console-auth">
            <p class="page-kicker">"CONSOLE / 403"</p>
            <h1 class="console-auth-title">"无访问权限"</h1>
            <p class="console-auth-note">"当前账号没有控制台权限。"</p>
            <A href="/" attr:class="ui-button">"返回主页"</A>
        </div>
    }
}

#[component]
fn ConsoleLoginForm() -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let pending = RwSignal::new(false);

    view! {
        <form
            class="console-form console-login-form"
            on:submit=move |ev| {
                ev.prevent_default();
                if pending.get_untracked() {
                    return;
                }

                pending.set(true);
                error.set(None);
                let username = username.get_untracked();
                let password = password.get_untracked();

                spawn_local(async move {
                    match login(username, password).await {
                        Ok(()) => {
                            let _ = window().location().set_href("/console");
                        }
                        Err(_) => {
                            pending.set(false);
                            error.set(Some("用户名或密码错误".to_string()));
                        }
                    }
                });
            }
        >
            <label class="field">
                <span class="field-label">"用户名"</span>
                <input
                    class="field-input"
                    type="text"
                    name="username"
                    autocomplete="username"
                    required=true
                    prop:value=move || username.get()
                    on:input=move |ev| username.set(event_target_value(&ev))
                />
            </label>
            <label class="field">
                <span class="field-label">"密码"</span>
                <input
                    class="field-input"
                    type="password"
                    name="password"
                    autocomplete="current-password"
                    required=true
                    prop:value=move || password.get()
                    on:input=move |ev| password.set(event_target_value(&ev))
                />
            </label>
            {move || error.get().map(|message| view! { <p class="form-error" role="alert">{message}</p> })}
            <button class="ui-button" type="submit" disabled=move || pending.get()>
                {move || if pending.get() { "登录中…" } else { "登录" }}
            </button>
        </form>
    }
}
