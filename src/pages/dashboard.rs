use crate::components::*;
use crate::layout::Route;
use crate::mock::*;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component]
pub fn DashboardPage() -> Html {
    let metrics = get_mock_metrics();
    let patients = get_mock_patients();
    let appointments = get_mock_appointments();
    let chart_data = get_chart_data();

    let at_risk = patients
        .iter()
        .filter(|p| p.risk_level == RiskLevel::High || p.risk_level == RiskLevel::Medium)
        .collect::<Vec<_>>();

    html! {
        <crate::layout::Layout show_sidebar={true}>
            <div class="bg-gray-50 min-h-screen">

                <div class="bg-white border-b border-gray-100 sticky top-0 z-40 shadow-soft">
                    <div class="px-8 py-6">
                        <h1 class="text-3xl font-bold text-gray-900">{"Clinic Dashboard"}</h1>
                        <p class="text-gray-600 mt-1">{"Welcome back to your clinic management portal"}</p>
                    </div>
                </div>


                <div class="p-8">

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8 animate-fade-in">
                        <MetricCard
                            title="No-Show Rate"
                            value={format!("{:.1}", metrics.no_show_rate)}
                            unit="%"
                            trend="↓ 2.3% vs last month"
                            trend_up={true}
                        />
                        <MetricCard
                            title="Confirmation Rate"
                            value={format!("{:.1}", metrics.confirmation_rate)}
                            unit="%"
                            trend="↑ 3.1% vs last month"
                            trend_up={true}
                        />
                        <MetricCard
                            title="Engagement Rate"
                            value={format!("{:.1}", metrics.engagement_rate)}
                            unit="%"
                            trend="↑ 5.2% vs last month"
                            trend_up={true}
                        />
                        <MetricCard
                            title="Active Patients"
                            value={format!("{}", metrics.active_patients)}
                            unit={format!("/ {}", metrics.total_patients)}
                            trend="3 new this month"
                            trend_up={true}
                        />
                    </div>

                    <div class="grid lg:grid-cols-3 gap-8">

                        <div class="lg:col-span-2 space-y-8">

                            <div class="card-hover p-6">
                                <h2 class="text-lg font-bold text-gray-900 mb-6">{"Weekly Engagement Trend"}</h2>
                                <SimpleChart data={chart_data} height={"250px"} />
                            </div>


                            <div class="card-hover p-6">
                                <div class="flex items-center justify-between mb-6">
                                    <h2 class="text-lg font-bold text-gray-900">{"Upcoming Appointments"}</h2>
                                    <span class="text-sm text-blue-600 font-medium cursor-pointer hover:text-blue-700">{"View All"}</span>
                                </div>
                                <div class="space-y-3">
                                    {for appointments.iter().map(|apt| {
                                        html! {
                                            <div key={apt.id.clone()} class="flex items-center justify-between p-4 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors">
                                                <div>
                                                    <p class="font-medium text-gray-900">{apt.patient_name.clone()}</p>
                                                    <p class="text-sm text-gray-600">{format!("{} at {}", apt.date, apt.time)}</p>
                                                </div>
                                                <Badge text={apt.status.label().to_string()} color={apt.status.color().to_string()} />
                                            </div>
                                        }
                                    })}
                                </div>
                            </div>
                        </div>


                        <div class="space-y-8">

                            <div class="card-hover p-6">
                                <h2 class="text-lg font-bold text-gray-900 mb-6">{"Patients at Risk"}</h2>
                                <div class="space-y-3">
                                    {if at_risk.is_empty() {
                                        html! {
                                            <p class="text-gray-500 text-sm">{"No patients at risk"}</p>
                                        }
                                    } else {
                                        html! {
                                            <>
                                                {for at_risk.iter().map(|patient| {
                                                    html! {
                                                        <Link<Route> key={patient.id.clone()} to={Route::Patient { id: patient.id.clone() }}>
                                                            <div class="p-3 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors cursor-pointer">
                                                                <div class="flex items-center justify-between mb-2">
                                                                    <p class="font-medium text-gray-900">{patient.name.clone()}</p>
                                                                    <Badge text={patient.risk_level.label().to_string()} color={patient.risk_level.color().to_string()} />
                                                                </div>
                                                                <div class="w-full bg-gray-200 rounded-full h-2">
                                                                    <div
                                                                        class="bg-blue-500 h-2 rounded-full transition-all"
                                                                        style={format!("width: {}%", patient.attendance_rate)}
                                                                    ></div>
                                                                </div>
                                                                <p class="text-xs text-gray-600 mt-1">{format!("Attendance: {:.0}%", patient.attendance_rate)}</p>
                                                            </div>
                                                        </Link<Route>>
                                                    }
                                                })}
                                            </>
                                        }
                                    }}
                                </div>
                            </div>


                            <div class="card-hover p-6">
                                <h2 class="text-lg font-bold text-gray-900 mb-4">{"Quick Stats"}</h2>
                                <div class="space-y-4">
                                    <div class="flex items-center justify-between">
                                        <span class="text-gray-600">{"Avg. Engagement"}</span>
                                        <span class="font-bold text-gray-900">{"82.5%"}</span>
                                    </div>
                                    <div class="flex items-center justify-between">
                                        <span class="text-gray-600">{"Total Sessions"}</span>
                                        <span class="font-bold text-gray-900">{"47"}</span>
                                    </div>
                                    <div class="flex items-center justify-between">
                                        <span class="text-gray-600">{"Parent Logins"}</span>
                                        <span class="font-bold text-gray-900">{"34"}</span>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </crate::layout::Layout>
    }
}
