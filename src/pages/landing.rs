use crate::layout::Route;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component]
pub fn LandingPage() -> Html {
    html! {
        <div class="bg-white">

            <nav class="fixed top-0 w-full bg-white border-b border-gray-100 z-50 shadow-soft">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-4 flex items-center justify-between">
                    <div class="flex items-center gap-3">
                        <div class="w-10 h-10 bg-blue-500 rounded-lg flex items-center justify-center font-bold text-white text-lg">
                            {"C"}
                        </div>
                        <h1 class="font-bold text-xl text-gray-900">{"YewClin"}</h1>
                    </div>
                    <div class="flex gap-4">
                        <Link<Route> to={Route::Dashboard}>
                            <button class="button-ghost">
                                {"Clinic Dashboard"}
                            </button>
                        </Link<Route>>
                        <Link<Route> to={Route::Parent}>
                            <button class="button-primary">
                                {"Parent Portal"}
                            </button>
                        </Link<Route>>
                    </div>
                </div>
            </nav>


            <section class="pt-32 pb-20 px-4 sm:px-6 lg:px-8 max-w-7xl mx-auto">
                <div class="grid md:grid-cols-2 gap-12 items-center animate-fade-in">
                    <div>
                        <h1 class="text-5xl md:text-6xl font-bold text-gray-900 mb-4 leading-tight">
                            {"Transform Speech Therapy "}
                            <span class="text-gradient">{"Outcomes"}</span>
                        </h1>
                        <p class="text-xl text-gray-600 mb-8 leading-relaxed">
                            {"Reduce no-shows by 40%, increase parental engagement, and provide measurable therapy outcomes with YewClin's modern clinic platform."}
                        </p>
                        <div class="flex gap-4">
                            <Link<Route> to={Route::Dashboard}>
                                <button class="button-primary px-8 py-3 text-lg">
                                    {"View Demo"}
                                </button>
                            </Link<Route>>
                            <button class="button-secondary px-8 py-3 text-lg">
                                {"Schedule Demo"}
                            </button>
                        </div>
                    </div>
                    <div class="bg-gradient-to-br from-blue-50 to-purple-50 rounded-2xl p-8 shadow-elevated">
                        <div class="aspect-video bg-white rounded-lg border border-gray-200 flex items-center justify-center">
                            <div class="text-center">
                                <div class="text-4xl mb-2">{"📊"}</div>
                                <p class="text-gray-500">{"Dashboard Preview"}</p>
                            </div>
                        </div>
                    </div>
                </div>
            </section>


            <section class="py-20 bg-gray-50 px-4 sm:px-6 lg:px-8">
                <div class="max-w-7xl mx-auto">
                    <div class="text-center mb-16">
                        <h2 class="text-4xl font-bold text-gray-900 mb-4">{"Why Choose YewClin?"}</h2>
                        <p class="text-xl text-gray-600">{"Designed for modern speech therapy clinics"}</p>
                    </div>

                    <div class="grid md:grid-cols-3 gap-8">
                        <BenefitCard
                            icon="✓"
                            title="Reduce No-Shows"
                            description="Automated appointment reminders and parent confirmations reduce no-show rates by up to 40%."
                        />
                        <BenefitCard
                            icon="👥"
                            title="Boost Engagement"
                            description="Weekly missions and progress tracking keep families engaged and motivated throughout therapy."
                        />
                        <BenefitCard
                            icon="📈"
                            title="Measurable Results"
                            description="Real-time metrics and progress charts demonstrate therapy impact to clinics and families."
                        />
                    </div>
                </div>
            </section>


            <section class="py-20 px-4 sm:px-6 lg:px-8">
                <div class="max-w-7xl mx-auto">
                    <div class="text-center mb-16">
                        <h2 class="text-4xl font-bold text-gray-900 mb-4">{"Simple, Transparent Pricing"}</h2>
                        <p class="text-xl text-gray-600">{"Choose the plan that fits your clinic"}</p>
                    </div>

                    <div class="grid md:grid-cols-2 gap-8">
                        <PricingCard
                            name="Starter"
                            price="$299"
                            patients="Up to 15 patients"
                            features={vec![
                                "Parent portal access".to_string(),
                                "Basic metrics dashboard".to_string(),
                                "Email support".to_string(),
                                "Mobile-friendly interface".to_string(),
                            ]}
                        />
                        <PricingCard
                            name="Professional"
                            price="$799"
                            patients="Unlimited patients"
                            features={vec![
                                "All Starter features".to_string(),
                                "Advanced analytics".to_string(),
                                "Priority support".to_string(),
                                "Custom branding".to_string(),
                                "API access".to_string(),
                            ]}
                            highlighted={true}
                        />
                    </div>
                </div>
            </section>


            <footer class="bg-gray-900 text-white py-12 px-4 sm:px-6 lg:px-8">
                <div class="max-w-7xl mx-auto grid md:grid-cols-4 gap-8">
                    <div>
                        <h3 class="font-bold mb-4">{"YewClin"}</h3>
                        <p class="text-gray-400">{"Modern speech therapy platform for clinics"}</p>
                    </div>
                    <div>
                        <h4 class="font-semibold mb-4">{"Product"}</h4>
                        <ul class="space-y-2 text-gray-400">
                            <li><a href="#" class="hover:text-white transition">{"Features"}</a></li>
                            <li><a href="#" class="hover:text-white transition">{"Pricing"}</a></li>
                        </ul>
                    </div>
                    <div>
                        <h4 class="font-semibold mb-4">{"Company"}</h4>
                        <ul class="space-y-2 text-gray-400">
                            <li><a href="#" class="hover:text-white transition">{"About"}</a></li>
                            <li><a href="#" class="hover:text-white transition">{"Contact"}</a></li>
                        </ul>
                    </div>
                    <div>
                        <h4 class="font-semibold mb-4">{"Legal"}</h4>
                        <ul class="space-y-2 text-gray-400">
                            <li><a href="#" class="hover:text-white transition">{"Privacy"}</a></li>
                            <li><a href="#" class="hover:text-white transition">{"Terms"}</a></li>
                        </ul>
                    </div>
                </div>
                <div class="border-t border-gray-800 mt-8 pt-8 text-center text-gray-400">
                    <p>{"© 2026 YewClin. All rights reserved."}</p>
                </div>
            </footer>
        </div>
    }
}

#[derive(Properties, Clone, PartialEq)]
struct BenefitCardProps {
    icon: String,
    title: String,
    description: String,
}

#[function_component]
fn BenefitCard(props: &BenefitCardProps) -> Html {
    html! {
        <div class="card-hover p-8 text-center">
            <div class="text-4xl mb-4">{props.icon.clone()}</div>
            <h3 class="text-xl font-bold text-gray-900 mb-3">{props.title.clone()}</h3>
            <p class="text-gray-600">{props.description.clone()}</p>
        </div>
    }
}

#[derive(Properties, Clone, PartialEq)]
struct PricingCardProps {
    name: String,
    price: String,
    patients: String,
    features: Vec<String>,
    #[prop_or_default]
    highlighted: bool,
}

#[function_component]
fn PricingCard(props: &PricingCardProps) -> Html {
    let card_class = if props.highlighted {
        "card-hover p-8 border-2 border-blue-500 relative"
    } else {
        "card-hover p-8"
    };

    html! {
        <div class={card_class}>
            {if props.highlighted {
                html! { <div class="absolute -top-3 left-1/2 transform -translate-x-1/2 bg-blue-500 text-white px-4 py-1 rounded-full text-sm font-semibold">{"Popular"}</div> }
            } else {
                html! {}
            }}
            <h3 class="text-2xl font-bold text-gray-900 mb-2">{props.name.clone()}</h3>
            <div class="mb-1">
                <span class="text-4xl font-bold text-gray-900">{props.price.clone()}</span>
                <span class="text-gray-600">{"/month"}</span>
            </div>
            <p class="text-gray-600 mb-6">{props.patients.clone()}</p>
            <ul class="space-y-3 mb-8">
                {for props.features.iter().map(|feature| {
                    html! {
                        <li key={feature.clone()} class="flex items-center gap-3">
                            <span class="text-green-500">{"✓"}</span>
                            <span class="text-gray-700">{feature.clone()}</span>
                        </li>
                    }
                })}
            </ul>
            <button class={if props.highlighted { "button-primary w-full" } else { "button-secondary w-full" }}>
                {"Get Started"}
            </button>
        </div>
    }
}
