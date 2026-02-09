#![windows_subsystem = "windows"]
extern crate native_windows_gui as nwg;
extern crate native_windows_derive as nwd;
use nwd::NwgUi;
use nwg::NativeUi;
use nwg::stretch::{style::{*, Dimension::*}, geometry::{Rect, Size}};
use std::{cell::RefCell, time::{Duration, Instant}, ops::Range};
use plotters::{prelude::*};

const FUNCTIONS: &[&str] = &[
    "y = x^2",
    "y = x^3",
    "y = 40 * sin(x)",
    "y = 40 * cos(x)",
    "y = tan(x)",
    "y = 40 * sin(x) * cos(x)",
    "y = 40 * sin(x) * cos(x) * tan(x)",
];

const X_ITER_Y_XX: Range<f64> = -4f64..4f64;
const Y_ITER_Y_XX: Range<f64> = -64f64..64f64;

fn y_xx(x: f64) -> f64
{
    x * x
}

fn y_xxx(x: f64) -> f64
{
    x * x * x
}

fn y_sin_x(x: f64) -> f64
{
    x.sin() * 40f64
}

fn y_cos_x(x: f64) -> f64
{
    x.cos() * 40f64
}

fn y_tan(x: f64) -> f64
{
    x.tan()
}

fn y_sincos_x(x: f64) -> f64
{
    x.sin() * x.cos() * 40f64
}

fn y_sincostan_x(x: f64) -> f64
{
    x.sin() * x.cos() * x.tan() * 40f64
}

#[derive(Default)]
pub struct PlottingData
{
    animation_start: Option<Instant>,
}

#[derive(Default, NwgUi)]
pub struct PlottingExample
{
    plotting_data: RefCell<PlottingData>,
    #[nwg_control(size: (900, 600), position: (300, 300), title: "그래프 설정")]
    #[nwg_events(
        OnInit: [PlottingExample::draw_graph],
        OnWindowClose: [nwg::stop_thread_dispatch()],
        OnResize: [PlottingExample::draw_graph],
    )]
    window: nwg::Window,
    #[nwg_layout(parent: window, min_size: [400, 250])]
    layout: nwg::GridLayout,
    #[nwg_control(parent: window)]
    #[nwg_layout_item(layout: layout, col: 0, row: 0, col_span: 3)]
    graph: nwg::Plotters,
    #[nwg_control(parent: window, interval: Duration::from_millis(1000/30))]
    #[nwg_events(OnTimerTick: [PlottingExample::draw_graph])]
    animation_timer: nwg::AnimationTimer,
    #[nwg_control(parent: window)]
    #[nwg_layout_item(layout: layout, col: 0, row: 3)]
    options_frame: nwg::Frame,
    #[nwg_layout(
        parent: options_frame,
        auto_size: false,
        flex_direction: FlexDirection::Column,
        padding: Rect{start: Points(5.0), end: Points(5.0), top: Points(5.0), bottom: Points(5.0)}
    )]
    options_layout: nwg::FlexboxLayout,
    #[nwg_control(parent: options_frame, text: "함수 종류")]
    #[nwg_layout_item(layout: options_layout, size: Size{width: Auto, height: Points(30.0)})]
    label1: nwg::Label,
    #[nwg_control(parent: options_frame, selected_index: Some(0), collection: FUNCTIONS.to_vec())]
    #[nwg_events(OnListBoxSelect: [PlottingExample::check_animate, PlottingExample::draw_graph])]
    #[nwg_layout_item(layout: options_layout, size: Size{width: Auto, height: Points(200.0)})]
    example_list: nwg::ListBox<&'static str>,
}

impl PlottingExample
{
    fn simple_chart(&self, f: fn(f64)->f64) -> Result<(), Box<dyn std::error::Error>>
    {
        let root = self.graph.draw().unwrap();
        let mut chart = ChartBuilder::on(&root)
            .caption("y = f(x)", ("sans-serif", 50).into_font())
            .margin(15)
            .x_label_area_size(30)
            .y_label_area_size(30)
            .build_cartesian_2d(X_ITER_Y_XX, Y_ITER_Y_XX)?;
        chart.configure_mesh()
            .light_line_style(ShapeStyle{color: TRANSPARENT, filled: false, stroke_width: 0})
            .draw()?;
        chart.draw_series(LineSeries::new((-200..=200).map(|x| x as f64 / 50.0).map(|x| (x, f(x))),
        &RED,
        ))?
            .legend(|(x,y)| PathElement::new(vec![(x, y), (x + 20, y)], &RED));
        chart.configure_series_labels()
            .background_style(&WHITE.mix(0.8))
            .border_style(&BLACK)
            .draw()?;
        Ok(())
    }
    
    fn draw_graph(&self)
    {
        let index = self.example_list.selection().unwrap_or(0);
        let result = match index
        {
            0 => self.simple_chart(y_xx),
            1 => self.simple_chart(y_xxx),
            2 => self.simple_chart(y_sin_x),
            3 => self.simple_chart(y_cos_x),
            4 => self.simple_chart(y_tan),
            5 => self.simple_chart(y_sincos_x),
            6 => self.simple_chart(y_sincostan_x),
            _ => unreachable!(),
        };
        if let Err(e) = result
        {
            let msg = format!("Error drawing chart: {:?}", e);
            nwg::modal_error_message(&self.window, "Error", &msg);
        }
    }
    
    fn check_animate(&self)
    {
        let index = self.example_list.selection().unwrap_or(0);
        if index == 4
        {
            self.plotting_data.borrow_mut().animation_start = Some(Instant::now());
            self.animation_timer.start();
        }
        else
        {
            self.animation_timer.stop();
        }
    }
}

fn main()
{
    nwg::init().expect("Failed to init Native Windows GUI");
    nwg::Font::set_global_family("Segoe UI").expect("Failed to set default font");
    let _app = PlottingExample::build_ui(Default::default()).expect("Failed");
    nwg::dispatch_thread_events();
}