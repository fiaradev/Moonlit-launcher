use horizon_mod_sdk::{
    Mod, Registration, game,
    render::{self, Corner, FillShape, Point, Rect, Shape, TextShape},
    storage,
    ui::{self, ButtonWidget, Widget},
};

const MODE_BUTTON: u32 = 1;
const SATURATION_BUTTON: u32 = 2;
const BACKGROUND: u32 = 0x7800_0000;
const SATURATION_COLOR: u32 = 0xFFFF_D54F;

struct MoonlitFps {
    performance_mode: bool,
    saturation_hud: bool,
    shown: String,
    shown_saturation: Option<f32>,
}

impl MoonlitFps {
    fn draw(&mut self) {
        let frame = render::frame_stats();
        let text = format!("{} fps  1% {}", frame.fps, frame.low);
        if self.shown == text {
            return;
        }
        let width = render::text_width(&text) + 4.0;
        render::set_corner(
            Corner::TopLeft,
            width,
            12.0,
            &[
                Shape::Fill(FillShape {
                    rect: Rect {
                        x: 0.0,
                        y: 0.0,
                        w: width,
                        h: 12.0,
                    },
                    color: BACKGROUND,
                }),
                Shape::Text(TextShape {
                    text: text.clone(),
                    at: Point { x: 2.0, y: 2.0 },
                    color: 0xFF_FFFF,
                    centered: false,
                    shadow: true,
                }),
            ],
        );
        self.shown = text;
    }

    fn page(&self) {
        let on = |enabled| if enabled { "ON" } else { "OFF" };
        ui::set_settings(&[
            Widget::Button(ButtonWidget {
                id: MODE_BUTTON,
                label: format!("Lightweight mode: {}", on(self.performance_mode)),
            }),
            Widget::Button(ButtonWidget {
                id: SATURATION_BUTTON,
                label: format!("AppleSkin saturation HUD: {}", on(self.saturation_hud)),
            }),
        ]);
    }

    fn draw_saturation(&mut self) {
        let saturation = game::get_saturation().map(|value| {
            if value.is_finite() {
                value.clamp(0.0, 20.0)
            } else {
                0.0
            }
        });
        if self.shown_saturation == saturation {
            return;
        }
        self.shown_saturation = saturation;

        let shapes = if self.saturation_hud {
            saturation.map_or_else(Vec::new, |value| {
                let (screen_w, screen_h) = render::gui_size();
                (0..10)
                    .filter_map(|icon| {
                        let fill = ((value - icon as f32 * 2.0).clamp(0.0, 2.0) * 4.0).round();
                        (fill > 0.0).then_some(Shape::Fill(FillShape {
                            rect: Rect {
                                x: (screen_w * 0.5).floor() + 91.0 - icon as f32 * 8.0 - 8.5,
                                y: screen_h - 33.0,
                                w: fill,
                                h: 2.0,
                            },
                            color: SATURATION_COLOR,
                        }))
                    })
                    .collect()
            })
        } else {
            Vec::new()
        };
        render::set_hud(&shapes);
    }
}

fn stored_mode() -> bool {
    storage::get("performance_mode")
        .and_then(|v| String::from_utf8(v).ok())
        .is_none_or(|value| value.trim() != "false")
}

fn stored_saturation_hud() -> bool {
    storage::get("saturation_hud")
        .and_then(|v| String::from_utf8(v).ok())
        .is_none_or(|value| value.trim() != "false")
}

impl Mod for MoonlitFps {
    fn init() -> Result<(Self, Registration), String> {
        let performance_mode = stored_mode();
        render::set_performance_mode(performance_mode);
        let fps = MoonlitFps {
            performance_mode,
            saturation_hud: stored_saturation_hud(),
            shown: String::new(),
            shown_saturation: None,
        };
        fps.page();
        Ok((fps, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        self.draw();
        self.draw_saturation();
    }

    fn ui_select(&mut self, id: u32, _row: u32) {
        match id {
            MODE_BUTTON => {
                self.performance_mode = !self.performance_mode;
                render::set_performance_mode(self.performance_mode);
                let _ = storage::set(
                    "performance_mode",
                    if self.performance_mode {
                        b"true"
                    } else {
                        b"false"
                    },
                );
            }
            SATURATION_BUTTON => {
                self.saturation_hud = !self.saturation_hud;
                let _ = storage::set(
                    "saturation_hud",
                    if self.saturation_hud {
                        b"true"
                    } else {
                        b"false"
                    },
                );
                self.shown_saturation = None;
                self.draw_saturation();
            }
            _ => return,
        }
        self.page();
    }

    fn ui_settings_opened(&mut self) {
        self.page();
    }
}

horizon_mod_sdk::export_mod!(MoonlitFps);
