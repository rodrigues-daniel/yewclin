use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct MetricCardProps {
    pub title: String,
    pub value: String,
    pub unit: String,
    pub trend: String,
    pub trend_up: bool,
}

#[function_component]
pub fn MetricCard(props: &MetricCardProps) -> Html {
    let trend_color = if props.trend_up {
        "text-green-600"
    } else {
        "text-red-600"
    };
    let trend_icon = if props.trend_up { "↑" } else { "↓" };

    html! {
        <div class="card-hover p-6">
            <p class="text-sm font-medium text-gray-600 mb-2">{props.title.clone()}</p>
            <div class="flex items-baseline gap-2">
                <span class="text-3xl font-bold text-gray-900">{props.value.clone()}</span>
                <span class="text-sm text-gray-500">{props.unit.clone()}</span>
            </div>
            <div class={format!("text-sm font-medium mt-3 {}", trend_color)}>
                {format!("{} {}", trend_icon, props.trend)}
            </div>
        </div>
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct TaskCardProps {
    pub title: String,
    pub description: String,
    pub status: String,
}

#[function_component]
pub fn TaskCard(props: &TaskCardProps) -> Html {
    let status_color = match props.status.as_str() {
        "Completed" => "bg-green-50 text-green-700",
        "In Progress" => "bg-blue-50 text-blue-700",
        _ => "bg-gray-50 text-gray-700",
    };

    html! {
        <div class="card-hover p-4">
            <div class="flex items-start justify-between gap-3">
                <div class="flex-1">
                    <h3 class="font-semibold text-gray-900 mb-1">{props.title.clone()}</h3>
                    <p class="text-sm text-gray-600">{props.description.clone()}</p>
                </div>
                <span class={format!("badge text-xs whitespace-nowrap {}", status_color)}>
                    {props.status.clone()}
                </span>
            </div>
        </div>
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct BadgeProps {
    pub text: String,
    pub color: String,
}

#[function_component]
pub fn Badge(props: &BadgeProps) -> Html {
    let color_class = match props.color.as_str() {
        "green" => "bg-green-50 text-green-700",
        "yellow" => "bg-yellow-50 text-yellow-700",
        "red" => "bg-red-50 text-red-700",
        _ => "bg-gray-50 text-gray-700",
    };

    html! {
        <span class={format!("badge {}", color_class)}>
            {props.text.clone()}
        </span>
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct ButtonProps {
    pub text: String,
    pub variant: String,
    pub onclick: Callback<MouseEvent>,
}

#[function_component]
pub fn Button(props: &ButtonProps) -> Html {
    let class = match props.variant.as_str() {
        "secondary" => "button-secondary",
        "ghost" => "button-ghost",
        _ => "button-primary",
    };

    let onclick = props.onclick.clone();
    html! {
        <button {onclick} class={class}>
            {props.text.clone()}
        </button>
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct SimpleChartProps {
    pub data: Vec<(String, f32)>,
    pub height: String,
}

#[function_component]
pub fn SimpleChart(props: &SimpleChartProps) -> Html {
    if props.data.is_empty() {
        return html! { <div class="text-gray-500">{"No data available"}</div> };
    }

    let max_value = props
        .data
        .iter()
        .map(|(_, v)| v)
        .cloned()
        .fold(0.0, f32::max);
    let min_value = 0.0;
    let range = if max_value > 0.0 {
        max_value - min_value
    } else {
        1.0
    };

    html! {
        <div class="w-full" style={format!("height: {}", props.height)}>
            <div class="flex items-end justify-between gap-2 h-full pb-4">
                {for props.data.iter().map(|(label, value)| {
                    let height_percent = if range > 0.0 { ((value - min_value) / range) * 100.0 } else { 0.0 };
                    html! {
                        <div key={label.clone()} class="flex flex-col items-center flex-1 gap-2">
                            <div class="w-full bg-gradient-to-b from-blue-400 to-blue-500 rounded-lg hover:from-blue-500 hover:to-blue-600 transition-all cursor-pointer shadow-soft relative group"
                                style={format!("height: {}%", height_percent.max(10.0))}>
                                <div class="absolute -top-8 left-1/2 transform -translate-x-1/2 bg-gray-900 text-white text-xs px-2 py-1 rounded whitespace-nowrap opacity-0 group-hover:opacity-100 transition-opacity">
                                    {format!("{:.1}%", value)}
                                </div>
                            </div>
                            <span class="text-xs text-gray-600 font-medium">{label.clone()}</span>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}
