use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq, Eq)]
pub enum Route {
    #[at("/")]
    Landing,
    #[at("/dashboard")]
    Dashboard,
    #[at("/patient/:id")]
    Patient { id: String },
    #[at("/parent")]
    Parent,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: Route) -> Html {
    match routes {
        Route::Landing => html! { <crate::pages::landing::LandingPage /> },
        Route::Dashboard => html! { <crate::pages::dashboard::DashboardPage /> },
        Route::Patient { id } => html! { <crate::pages::patient::PatientPage {id} /> },
        Route::Parent => html! { <crate::pages::parent::ParentPage /> },
        Route::NotFound => html! {
            <div class="flex items-center justify-center min-h-screen">
                <div class="text-center">
                    <h1 class="text-4xl font-bold text-gray-900 mb-2">{"404"}</h1>
                    <p class="text-gray-600 mb-4">{"Page not found"}</p>
                    <Link<Route> to={Route::Landing}>
                        <button class="button-primary">
                            {"Go Home"}
                        </button>
                    </Link<Route>>
                </div>
            </div>
        },
    }
}

#[function_component]
pub fn Sidebar() -> Html {
    html! {
        <aside class="w-64 bg-gradient-to-b from-blue-600 to-blue-700 text-white flex flex-col shadow-elevated fixed h-screen left-0 top-0">
            <div class="p-6 border-b border-blue-500">
                <div class="flex items-center gap-3">
                    <div class="w-10 h-10 bg-blue-400 rounded-lg flex items-center justify-center font-bold text-lg">
                        {"C"}
                    </div>
                    <div>
                        <h1 class="font-bold text-lg">{"YewClin"}</h1>
                        <p class="text-xs text-blue-200">{"Speech Therapy"}</p>
                    </div>
                </div>
            </div>

            <nav class="flex-1 p-4 space-y-2">
                <NavLink to={Route::Dashboard} label="Dashboard" icon="📊" />
                <NavLink to={Route::Landing} label="Landing" icon="🏠" />
                <NavLink to={Route::Parent} label="Parent Portal" icon="👨‍👩‍👧" />
            </nav>

            <div class="p-4 border-t border-blue-500">
                <div class="bg-blue-500 bg-opacity-30 rounded-lg p-4">
                    <p class="text-sm font-medium mb-2">{"Clinic Status"}</p>
                    <div class="flex items-center gap-2">
                        <div class="w-2 h-2 bg-green-400 rounded-full animate-pulse"></div>
                        <span class="text-sm">{"Active"}</span>
                    </div>
                </div>
            </div>
        </aside>
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct NavLinkProps {
    pub to: Route,
    pub label: String,
    pub icon: String,
}

#[function_component]
fn NavLink(props: &NavLinkProps) -> Html {
    html! {
        <Link<Route> to={props.to.clone()}>
            <div class="flex items-center gap-3 px-4 py-3 text-blue-100 hover:bg-blue-500 rounded-lg transition-colors cursor-pointer">
                <span class="text-lg">{props.icon.clone()}</span>
                <span class="font-medium">{props.label.clone()}</span>
            </div>
        </Link<Route>>
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct LayoutProps {
    pub children: html::Children,
    pub show_sidebar: bool,
}

#[function_component]
pub fn Layout(props: &LayoutProps) -> Html {
    html! {
        <div class="flex">
            {if props.show_sidebar {
                html! { <Sidebar /> }
            } else {
                html! {}
            }}
            <main class={if props.show_sidebar { "ml-64 w-full" } else { "w-full" }}>
                {for props.children.iter()}
            </main>
        </div>
    }
}
