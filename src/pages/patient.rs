use crate::components::*;
use crate::layout::Route;
use crate::mock::*;
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct PatientPageProps {
    pub id: String,
}

#[function_component]
pub fn PatientPage(props: &PatientPageProps) -> Html {
    let patients = get_mock_patients();
    let patient = patients.iter().find(|p| p.id == props.id).cloned();
    let tasks = get_mock_tasks();

    if let Some(patient) = patient {
        html! {
            <crate::layout::Layout show_sidebar={true}>
                <div class="bg-gray-50 min-h-screen">
                    <div class="bg-white border-b border-gray-100 sticky top-0 z-40 shadow-soft">
                        <div class="px-8 py-4">
                            <Link<Route> to={Route::Dashboard}>
                                <span class="text-blue-600 hover:text-blue-700 text-sm font-medium mb-2 inline-flex items-center gap-1">
                                    {"← Back to Dashboard"}
                                </span>
                            </Link<Route>>
                            <h1 class="text-3xl font-bold text-gray-900">{patient.name.clone()}</h1>
                            <p class="text-gray-600 mt-1">{patient.diagnosis.clone()}</p>
                        </div>
                    </div>

                    <div class="p-8">
                        <div class="grid lg:grid-cols-3 gap-8">
                            <div class="lg:col-span-2 space-y-8">
                                <div class="card-hover p-6">
                                    <h2 class="text-lg font-bold text-gray-900 mb-6">{"Patient Overview"}</h2>
                                    <div class="grid md:grid-cols-2 gap-6">
                                        <div>
                                            <p class="text-sm text-gray-600 mb-1">{"Age"}</p>
                                            <p class="text-2xl font-bold text-gray-900">{format!("{} years old", patient.age)}</p>
                                        </div>
                                        <div>
                                            <p class="text-sm text-gray-600 mb-1">{"Engagement Score"}</p>
                                            <div class="flex items-baseline gap-2">
                                                <p class="text-2xl font-bold text-gray-900">{format!("{:.1}", patient.engagement_score)}</p>
                                                <p class="text-gray-600">{"/100"}</p>
                                            </div>
                                        </div>
                                        <div>
                                            <p class="text-sm text-gray-600 mb-1">{"Attendance Rate"}</p>
                                            <p class="text-2xl font-bold text-gray-900">{format!("{:.0}%", patient.attendance_rate)}</p>
                                        </div>
                                        <div>
                                            <p class="text-sm text-gray-600 mb-1">{"Risk Level"}</p>
                                            <Badge text={patient.risk_level.label().to_string()} color={patient.risk_level.color().to_string()} />
                                        </div>
                                    </div>
                                </div>

                                <div class="card-hover p-6">
                                    <h2 class="text-lg font-bold text-gray-900 mb-6">{"Engagement Trend"}</h2>
                                    <SimpleChart
                                        data={vec![
                                            ("Week 1".to_string(), 72.0),
                                            ("Week 2".to_string(), 78.0),
                                            ("Week 3".to_string(), 81.0),
                                            ("Week 4".to_string(), 85.5),
                                        ]}
                                        height={"250px"}
                                    />
                                </div>

                                <div class="card-hover p-6">
                                    <div class="flex items-center justify-between mb-6">
                                        <h2 class="text-lg font-bold text-gray-900">{"Weekly Tasks"}</h2>
                                        <button class="button-primary text-sm px-4 py-2">
                                            {"+ Assign Task"}
                                        </button>
                                    </div>
                                    <div class="space-y-3">
                                        {for tasks.iter().map(|task| {
                                            html! {
                                                <TaskCard
                                                    key={task.id.clone()}
                                                    title={task.title.clone()}
                                                    description={task.description.clone()}
                                                    status={task.status.label().to_string()}
                                                />
                                            }
                                        })}
                                    </div>
                                </div>
                            </div>

                            <div class="space-y-8">
                                <div class="card-hover p-6">
                                    <h3 class="text-lg font-bold text-gray-900 mb-4">{"Therapy Summary"}</h3>
                                    <div class="space-y-4">
                                        <div>
                                            <p class="text-sm text-gray-600 mb-2">{"Sessions This Month"}</p>
                                            <p class="text-3xl font-bold text-gray-900">{"8"}</p>
                                        </div>
                                        <div>
                                            <p class="text-sm text-gray-600 mb-2">{"Avg. Duration"}</p>
                                            <p class="text-3xl font-bold text-gray-900">{"45min"}</p>
                                        </div>
                                        <div>
                                            <p class="text-sm text-gray-600 mb-2">{"Parent Check-ins"}</p>
                                            <p class="text-3xl font-bold text-gray-900">{"6"}</p>
                                        </div>
                                    </div>
                                </div>

                                <div class="card-hover p-6">
                                    <h3 class="text-lg font-bold text-gray-900 mb-4">{"Quick Actions"}</h3>
                                    <div class="space-y-2">
                                        <button class="w-full button-primary">
                                            {"📝 Add Notes"}
                                        </button>
                                        <button class="w-full button-secondary">
                                            {"📧 Contact Parent"}
                                        </button>
                                        <button class="w-full button-secondary">
                                            {"🎯 Update Goals"}
                                        </button>
                                    </div>
                                </div>

                                <div class="card-hover p-6 bg-gradient-to-br from-blue-50 to-blue-100">
                                    <h3 class="text-lg font-bold text-gray-900 mb-4">{"Engagement Status"}</h3>
                                    <div class="flex items-center gap-3 mb-3">
                                        <div class="w-4 h-4 bg-green-500 rounded-full animate-pulse"></div>
                                        <span class="font-medium text-gray-700">{"Very Engaged"}</span>
                                    </div>
                                    <p class="text-sm text-gray-600">{"This patient shows excellent engagement with therapy activities and parental involvement is high."}</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </crate::layout::Layout>
        }
    } else {
        html! {
            <crate::layout::Layout show_sidebar={true}>
                <div class="flex items-center justify-center min-h-screen">
                    <div class="text-center">
                        <h1 class="text-3xl font-bold text-gray-900 mb-2">{"Patient Not Found"}</h1>
                        <p class="text-gray-600 mb-6">{"The patient you're looking for doesn't exist."}</p>
                        <Link<Route> to={Route::Dashboard}>
                            <button class="button-primary">
                                {"Back to Dashboard"}
                            </button>
                        </Link<Route>>
                    </div>
                </div>
            </crate::layout::Layout>
        }
    }
}
