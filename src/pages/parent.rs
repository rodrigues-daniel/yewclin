use crate::components::*;
use crate::layout::Route;
use crate::mock::*;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component]
pub fn ParentPage() -> Html {
    let tasks = get_mock_tasks();

    html! {
        <div class="bg-white min-h-screen">

            <div class="sticky top-0 z-40 bg-white border-b border-gray-100 shadow-soft">
                <div class="px-4 py-4 flex items-center justify-between">
                    <Link<Route> to={Route::Landing} classes="flex items-center gap-2">
                        <div class="w-10 h-10 bg-blue-500 rounded-lg flex items-center justify-center font-bold text-white text-lg">
                            {"C"}
                        </div>
                        <h1 class="font-bold text-lg text-gray-900">{"YewClin"}</h1>
                    </Link<Route>>
                    <div class="text-sm text-gray-600">{"Parent Portal"}</div>
                </div>
            </div>


            <div class="px-4 py-6 max-w-2xl mx-auto pb-20">

                <div class="mb-8 animate-fade-in">
                    <h1 class="text-3xl font-bold text-gray-900 mb-2">{"Welcome, Parent!"}</h1>
                    <p class="text-gray-600">{"Here's what's happening with your child's therapy"}</p>
                </div>


                <div class="card-hover p-6 mb-6">
                    <div class="flex items-center justify-between mb-4">
                        <h2 class="text-lg font-bold text-gray-900">{"This Week's Progress"}</h2>
                        <span class="text-sm font-medium text-green-600 bg-green-50 px-3 py-1 rounded-full">{"On Track"}</span>
                    </div>
                    <div class="w-full bg-gray-200 rounded-full h-4 mb-3 overflow-hidden">
                        <div class="bg-gradient-to-r from-blue-500 to-purple-500 h-4 rounded-full transition-all" style="width: 75%;"></div>
                    </div>
                    <p class="text-sm text-gray-600">{"3 of 4 tasks completed"}</p>
                </div>


                <div class="card-hover p-6 mb-6 border-2 border-blue-200 bg-gradient-to-br from-blue-50 to-purple-50">
                    <div class="flex items-start gap-4 mb-4">
                        <div class="text-4xl">{"🎯"}</div>
                        <div>
                            <h3 class="text-lg font-bold text-gray-900">{"Weekly Mission"}</h3>
                            <p class="text-sm text-gray-600">{"Speech Practice Challenge"}</p>
                        </div>
                    </div>
                    <p class="text-gray-700 mb-4">{"Help your child practice 10 new words this week. Record short videos for each word and share with the therapist."}</p>
                    <div class="flex gap-3">
                        <button class="flex-1 button-primary">
                            {"📹 Upload Video"}
                        </button>
                        <button class="flex-1 button-secondary">
                            {"📋 View Details"}
                        </button>
                    </div>
                </div>


                <div class="card-hover p-6 mb-6">
                    <h3 class="text-lg font-bold text-gray-900 mb-4">{"Reward Stars"}</h3>
                    <div class="flex items-center gap-3 mb-6">
                        {for (0..5).map(|i| {
                            let filled = i < 3;
                            html! {
                                <div key={i} class={if filled { "text-3xl animate-pulse-glow" } else { "text-3xl opacity-30" }}>
                                    {"⭐"}
                                </div>
                            }
                        })}
                    </div>
                    <p class="text-sm text-gray-600">{"3 stars earned this month - Great job! Keep it up to unlock rewards."}</p>
                </div>


                <div class="mb-6">
                    <h3 class="text-lg font-bold text-gray-900 mb-4">{"Tasks for This Week"}</h3>
                    <div class="space-y-3">
                        {for tasks.iter().enumerate().map(|(_idx, task)| {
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


                <div class="card-hover p-6 mb-6 border-l-4 border-purple-500 bg-purple-50">
                    <h3 class="text-lg font-bold text-gray-900 mb-3">{"💡 Engagement Tip"}</h3>
                    <p class="text-gray-700 mb-3">{"Make practice sessions fun! Try practicing speech exercises while playing games or during daily activities."}</p>
                    <button class="text-purple-600 font-medium hover:text-purple-700 text-sm">
                        {"Learn More Tips →"}
                    </button>
                </div>


                <div class="grid grid-cols-3 gap-4 mb-6">
                    <div class="card-hover p-4 text-center">
                        <p class="text-2xl font-bold text-blue-600 mb-1">{"8"}</p>
                        <p class="text-xs text-gray-600">{"Sessions"}</p>
                    </div>
                    <div class="card-hover p-4 text-center">
                        <p class="text-2xl font-bold text-green-600 mb-1">{"95%"}</p>
                        <p class="text-xs text-gray-600">{"Attendance"}</p>
                    </div>
                    <div class="card-hover p-4 text-center">
                        <p class="text-2xl font-bold text-purple-600 mb-1">{"85"}</p>
                        <p class="text-xs text-gray-600">{"Engagement"}</p>
                    </div>
                </div>


                <div class="card-hover p-6 bg-gradient-to-r from-blue-50 to-blue-100">
                    <h3 class="text-lg font-bold text-gray-900 mb-2">{"Need Support?"}</h3>
                    <p class="text-gray-700 mb-4">{"Have questions about your child's therapy? Contact the clinic directly."}</p>
                    <button class="w-full button-primary">
                        {"📧 Message Therapist"}
                    </button>
                </div>
            </div>
        </div>
    }
}
