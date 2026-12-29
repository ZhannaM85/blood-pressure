use leptos::prelude::*;

use crate::chart;
use crate::clock::today_iso;
use crate::i18n::Dict;
use crate::model::Book;

#[component]
pub fn Charts(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
    let range = RwSignal::new(Some(7u16));
    let active = RwSignal::new(None::<usize>);
    let model = Memo::new(move |_| chart::build(&book.get(), &today_iso(), range.get()));
    Effect::new(move |_| {
        let _ = range.get();
        active.set(None);
    });
    let close_tooltip = window_event_listener(leptos::ev::click, move |_| active.set(None));
    on_cleanup(move || close_tooltip.remove());

    view! {
        <section class="chart-panel">
            <div class="choices" role="group">
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(7)).to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(Some(7));
                    }
                >
                    {move || dict.get().days_7}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(14)).to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(Some(14));
                    }
                >
                    {move || dict.get().days_14}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(30)).to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(Some(30));
                    }
                >
                    {move || dict.get().days_30}
                </button>
                <button
                    type="button"
                    aria-pressed=move || range.get().is_none().to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(None);
                    }
                >
                    {move || dict.get().days_all}
                </button>
            </div>
            {move || match model.get() {
                None => view! { <p class="empty">{dict.get().no_readings}</p> }.into_any(),
                Some(chart) => {
                    let target_sys = chart.target_sys_y;
                    let target_dia = chart.target_dia_y;
                    let sys_segments = chart.sys_segments.clone();
                    let dia_segments = chart.dia_segments.clone();
                    let pulse_segments = chart.pulse_segments.clone();
                    let points = chart.points.clone();
                    let point_count = points.len();
                    let pressure_ticks = chart.pressure_ticks.clone();
                    let pulse_ticks = chart.pulse_ticks.clone();
                    let marks = chart::day_marks(&chart.start, &chart.end);
                    let ticks = chart::pick_axis_ticks(&marks, |date| {
                        dict.get().format_date(date)
                    });
                    let grid_xs: Vec<f32> = marks
                        .iter()
                        .filter(|mark| ticks.iter().any(|tick| tick.date == mark.date))
                        .map(|mark| mark.x)
                        .collect();
                    let axis_mid = (chart::TOP + chart::BOTTOM) / 2.0;
                    view! {
                        <div class="chart-legend">
                            <span class="sys">{move || dict.get().systolic}</span>
                            <span class="dia">{move || dict.get().diastolic}</span>
                            <span class="pulse">{move || dict.get().pulse}</span>
                        </div>
                        <div class="chart-wrap">
                            <svg
                                class="chart-svg"
                                viewBox="0 0 320 242"
                                role="img"
                                aria-label=move || {
                                    format!(
                                        "{} / {}",
                                        dict.get().chart_pressure,
                                        dict.get().chart_pulse
                                    )
                                }
                            >
                                <text
                                    class="chart-axis pressure"
                                    transform=format!("rotate(-90 11 {axis_mid})")
                                    x="11"
                                    y=axis_mid
                                    text-anchor="middle"
                                >
                                    {move || dict.get().chart_pressure}
                                </text>
                                <text
                                    class="chart-axis pulse"
                                    transform=format!("rotate(90 309 {axis_mid})")
                                    x="309"
                                    y=axis_mid
                                    text-anchor="middle"
                                >
                                    {move || dict.get().chart_pulse}
                                </text>
                                {pressure_ticks.into_iter().map(|tick| {
                                    let y = tick.y;
                                    let value = tick.value.to_string();
                                    view! {
                                        <line class="chart-grid" x1=chart::LEFT x2=chart::RIGHT y1=y y2=y />
                                        <text class="chart-tick pressure" x="36" y=y + 3.0 text-anchor="end">{value}</text>
                                    }
                                }).collect_view()}
                                {pulse_ticks.into_iter().map(|tick| {
                                    let y = tick.y;
                                    let value = tick.value.to_string();
                                    view! {
                                        <text class="chart-tick pulse" x="288" y=y + 3.0>{value}</text>
                                    }
                                }).collect_view()}
                                {grid_xs.into_iter().map(|x| {
                                    view! {
                                        <line class="chart-grid" x1=x x2=x y1=chart::TOP y2=chart::BOTTOM />
                                    }
                                }).collect_view()}
                                <line class="chart-target" x1=chart::LEFT x2=chart::RIGHT y1=target_sys y2=target_sys />
                                <line class="chart-target" x1=chart::LEFT x2=chart::RIGHT y1=target_dia y2=target_dia />
                                {sys_segments.into_iter().map(|d| view! { <path class="chart-line sys" d=d /> }).collect_view()}
                                {dia_segments.into_iter().map(|d| view! { <path class="chart-line dia" d=d /> }).collect_view()}
                                {pulse_segments.into_iter().map(|d| view! { <path class="chart-line pulse" d=d /> }).collect_view()}
                                {points.clone().into_iter().map(|point| {
                                    let x = point.x;
                                    let sys_y = point.sys_y;
                                    view! { <circle class="chart-dot sys" cx=x cy=sys_y r="3.5" /> }
                                }).collect_view()}
                                {points.clone().into_iter().map(|point| {
                                    let x = point.x;
                                    let dia_y = point.dia_y;
                                    view! { <circle class="chart-dot dia" cx=x cy=dia_y r="3.5" /> }
                                }).collect_view()}
                                {points.clone().into_iter().filter_map(|point| {
                                    let pulse_y = point.pulse_y?;
                                    let x = point.x;
                                    Some(view! { <circle class="chart-dot pulse" cx=x cy=pulse_y r="3.5" /> })
                                }).collect_view()}
                                {points.into_iter().enumerate().map(|(index, point)| {
                                    let sys_y = point.sys_y;
                                    let x = point.x;
                                    view! {
                                        <circle
                                            class="chart-point"
                                            cx=x
                                            cy=sys_y
                                            r="10"
                                            on:click=move |event| {
                                                event.stop_propagation();
                                                active.set(Some(index));
                                            }
                                            on:pointerenter=move |_| active.set(Some(index))
                                        />
                                    }
                                }).collect_view()}
                                {ticks.into_iter().map(|tick| {
                                    let x = tick.x;
                                    let anchor = tick.anchor;
                                    let head = tick.head;
                                    let year = tick.year;
                                    view! {
                                        <text class="chart-tick date" x=x y="196" text-anchor=anchor>{head}</text>
                                        <text class="chart-tick date" x=x y="208" text-anchor=anchor>{year}</text>
                                    }
                                }).collect_view()}
                            </svg>
                            {move || {
                                let index = active.get()?;
                                let chart = model.get()?;
                                let point = chart.points.get(index)?;
                                let (left, top) = chart::tooltip_origin(point.x, point.sys_y);
                                let dict = dict.get();
                                let pulse = point.pulse.map(|pulse| pulse.to_string()).unwrap_or_else(|| "–".into());
                                Some(view! {
                                    <div
                                        class="chart-tooltip"
                                        style=format!(
                                            "left:{:.1}%;top:{:.1}%",
                                            left / chart::WIDTH * 100.0,
                                            top / chart::HEIGHT * 100.0
                                        )
                                        on:click=move |event| event.stop_propagation()
                                        on:pointerdown=move |event| event.stop_propagation()
                                        on:pointermove=move |event| event.stop_propagation()
                                    >
                                        <p>{dict.format_date(&point.date)}</p>
                                        <p>{format!("{} / {}", point.systolic, point.diastolic)}</p>
                                        <p>{format!("{} {}", dict.pulse, pulse)}</p>
                                    </div>
                                })
                            }}
                        </div>
                        <span class="sr-only">{point_count}</span>
                    }.into_any()
                }
            }}
        </section>
    }
}
