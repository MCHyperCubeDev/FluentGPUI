use button::{Button, ButtonVariants};
use date_picker::{DatePicker, DatePickerState};
use fluent_gpui::selection;
use fluent_gpui::{
    Orientation, TextStyle, Theme,
    controls::*,
    material::{self, Backdrop, BackdropStatus},
    navigation::Pager,
    pickers, stack_panel, wrap_panel,
};
use gpui::{
    App, Application, Bounds, Context, Entity, Subscription, Window, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, prelude::*, px, size,
};
use input::{Input, InputEvent, InputState};
use select::{SearchableVec, Select, SelectState};
use slider::{Slider, SliderEvent, SliderState};

struct Gallery {
    ink: Entity<fluent_gpui::ink::InkCanvas>,
    source_checkbox: Entity<selection::CheckBox>,
    source_toggle: Entity<selection::ToggleButton>,
    source_switch: Entity<selection::ToggleSwitch>,
    behavior_events: Vec<String>,
    behavior_enabled: bool,
    dark: bool,
    checked: bool,
    radio: usize,
    rating: usize,
    expanded: bool,
    pager: Pager,
    time: pickers::Time,
    tab: usize,
    backdrop: Backdrop,
    status: BackdropStatus,
    text: Entity<InputState>,
    password: Entity<InputState>,
    editor: Entity<InputState>,
    slider: Entity<SliderState>,
    select: Entity<SelectState<SearchableVec<&'static str>>>,
    date: Entity<DatePickerState>,
    color: Entity<color_picker::ColorPickerState>,
    calendar: Entity<calendar::CalendarState>,
    events: Vec<Subscription>,
}
impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| TextBox::state(window, cx).placeholder("输入文字，支持中文输入法"));
        let password = cx.new(|cx| PasswordBox::state(window, cx).placeholder("密码"));
        let editor = cx.new(|cx| RichEditBox::state(window, cx).placeholder("多行文本"));
        let slider = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(35.));
        let source_checkbox = cx.new(|cx| {
            selection::CheckBox::new("原版三态 CheckBox", window, cx)
                .with_state(selection::CheckBoxState::new(None, true))
        });
        let source_toggle = cx.new(|cx| {
            selection::ToggleButton::new("原版三态 ToggleButton", window, cx).with_state(
                selection::ToggleButtonState::new(selection::CheckedState::Unchecked, true),
            )
        });
        let source_switch = cx.new(|cx| {
            selection::ToggleSwitch::new(window, cx)
                .header("原版 ToggleSwitch")
                .content("开启", "关闭")
        });
        let events = vec![
            cx.subscribe(
                &source_checkbox,
                |view, _, event: &selection::SelectionEvent, cx| {
                    view.record_behavior("CheckBox", event, cx);
                },
            ),
            cx.subscribe(
                &source_toggle,
                |view, _, event: &selection::SelectionEvent, cx| {
                    view.record_behavior("ToggleButton", event, cx);
                },
            ),
            cx.subscribe(
                &source_switch,
                |view, _, event: &selection::SelectionEvent, cx| {
                    view.record_behavior("ToggleSwitch", event, cx);
                },
            ),
            cx.subscribe(&text, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&slider, |_, _, _: &SliderEvent, cx| cx.notify()),
        ];
        Self {
            source_checkbox,
            source_toggle,
            source_switch,
            behavior_events: Vec::new(),
            behavior_enabled: true,
            ink: cx.new(|_| fluent_gpui::ink::InkCanvas::new()),
            dark: false,
            checked: false,
            radio: 0,
            rating: 3,
            expanded: true,
            pager: Pager::new(20),
            time: pickers::Time::new(12, 30).unwrap(),
            tab: 0,
            backdrop: Backdrop::Mica,
            status: material::apply(window, Backdrop::Mica, Theme::LIGHT),
            text,
            password,
            editor,
            slider,
            select: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(vec!["Fluent", "GPUI", "Windows"]),
                    None,
                    window,
                    cx,
                )
                .searchable(true)
            }),
            date: cx.new(|cx| DatePickerState::new(window, cx)),
            color: cx.new(|cx| color_picker::ColorPickerState::new(window, cx)),
            calendar: cx.new(|cx| calendar::CalendarState::new(window, cx)),
            events,
        }
    }
    fn record_behavior(
        &mut self,
        name: &str,
        event: &selection::SelectionEvent,
        cx: &mut Context<Self>,
    ) {
        self.behavior_events.push(format!("{name} {event:?}"));
        if self.behavior_events.len() > 16 {
            self.behavior_events.remove(0);
        }
        cx.notify();
    }
    fn sync_material(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = if self.dark { Theme::DARK } else { Theme::LIGHT };
        theme.apply(Some(window), cx);
        self.status = material::apply(window, self.backdrop, theme);
        cx.notify();
    }
}
impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = if self.dark { Theme::DARK } else { Theme::LIGHT };
        let _ = &self.events;
        let mut material_buttons = wrap_panel(8.);
        for (name, material) in [
            ("纯色", Backdrop::Solid),
            ("Mica", Backdrop::Mica),
            ("Mica Alt", Backdrop::MicaAlt),
            ("亚克力", Backdrop::Acrylic),
            ("薄亚克力", Backdrop::ThinAcrylic),
        ] {
            let b = Button::new(name).label(name);
            material_buttons = material_buttons.child(
                if material == self.backdrop {
                    b.primary()
                } else {
                    b
                }
                .on_click(cx.listener(move |view, _, window, cx| {
                    view.backdrop = material;
                    view.sync_material(window, cx)
                })),
            );
        }
        let input_panel = stack_panel(Orientation::Vertical, 12.)
            .child(theme.text_block("输入", TextStyle::Subtitle))
            .child(TextBox::view(&self.text))
            .child(theme.text_block(
                format!("当前文本  {}", self.text.read(cx).value()),
                TextStyle::Body,
            ))
            .child(PasswordBox::view(&self.password))
            .child(Input::new(&self.editor).h(px(120.)))
            .child(Select::new(&self.select).placeholder("搜索并选择"))
            .child(Slider::new(&self.slider))
            .child(format!(
                "滑块值  {:.0}",
                self.slider.read(cx).value().start()
            ));
        let selection_panel = stack_panel(Orientation::Vertical, 12.)
            .child(theme.text_block("选择与分页", TextStyle::Subtitle))
            .child(
                checkbox::Checkbox::new("check")
                    .label("复选框")
                    .checked(self.checked)
                    .on_click(cx.listener(|view, value: &bool, _, cx| {
                        view.checked = *value;
                        cx.notify()
                    })),
            )
            .children((0..3).map(|i| {
                radio::Radio::new(("radio", i))
                    .label(format!("选项 {}", i + 1))
                    .checked(self.radio == i)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.radio = i;
                        cx.notify()
                    }))
            }))
            .child(pickers::rating("rating", self.rating, 5, {
                let listener = cx.listener(|view, value: &usize, _, cx| {
                    view.rating = *value;
                    cx.notify()
                });
                move |value, w, cx| listener(&value, w, cx)
            }))
            .child(pickers::pager("pager", self.pager, {
                let listener = cx.listener(|view, value: &usize, _, cx| {
                    view.pager.select(*value);
                    cx.notify()
                });
                move |value, w, cx| listener(&value, w, cx)
            }))
            .child(format!("第 {} 页", self.pager.index().unwrap_or(0) + 1));
        let pickers_panel = stack_panel(Orientation::Vertical, 12.)
            .child(theme.text_block("日期、时间与颜色", TextStyle::Subtitle))
            .child(DatePicker::new(&self.date))
            .child(pickers::time_picker("time", self.time, {
                let view = cx.entity().downgrade();
                move |value, window, cx| {
                    let _ = view.update(cx, |view, cx| {
                        view.time = value;
                        cx.notify();
                    });
                    let _ = window;
                }
            }))
            .child(color_picker::ColorPicker::new(&self.color))
            .child(calendar::Calendar::new(&self.calendar));
        let behavior_panel = stack_panel(Orientation::Vertical, 12.)
            .child(theme.text_block("源码状态与事件", TextStyle::Subtitle))
            .child(self.source_checkbox.clone())
            .child(self.source_toggle.clone())
            .child(self.source_switch.clone())
            .child(format!(
                "CheckBox {:?} / ToggleButton {:?} / Switch {}",
                self.source_checkbox.read(cx).state().value(),
                self.source_toggle.read(cx).state().value(),
                self.source_switch.read(cx).state().value()
            ))
            .child(
                wrap_panel(8.)
                    .child(
                        Button::new("behavior-enable")
                            .label(if self.behavior_enabled {
                                "禁用用户输入"
                            } else {
                                "启用用户输入"
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.behavior_enabled = !view.behavior_enabled;
                                let enabled = view.behavior_enabled;
                                view.source_checkbox
                                    .update(cx, |control, cx| control.set_enabled(enabled, cx));
                                view.source_toggle
                                    .update(cx, |control, cx| control.set_enabled(enabled, cx));
                                view.source_switch
                                    .update(cx, |control, cx| control.set_enabled(enabled, cx));
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("behavior-null")
                            .label("程序设为 Indeterminate")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.source_checkbox.update(cx, |control, cx| {
                                    control.set_checked(selection::CheckedState::Indeterminate, cx)
                                });
                                view.source_toggle.update(cx, |control, cx| {
                                    control.set_checked(selection::CheckedState::Indeterminate, cx)
                                });
                            })),
                    )
                    .child(
                        Button::new("behavior-log-clear")
                            .label("清空事件日志")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.behavior_events.clear();
                                cx.notify();
                            })),
                    ),
            )
            .children(self.behavior_events.iter().cloned());
        let content = match self.tab {
            0 => input_panel,
            1 => selection_panel,
            2 => pickers_panel,
            3 => behavior_panel,
            _ => stack_panel(Orientation::Vertical, 8.)
                .child(fluent_gpui::ink::toolbar(&self.ink))
                .child(self.ink.clone()),
        };
        let main =
            stack_panel(Orientation::Vertical, 16.)
                .child(theme.text_block("Fluent GPUI 控件库", TextStyle::Title))
                .child(
                    switch::Switch::new("dark")
                        .label("深色模式")
                        .checked(self.dark)
                        .on_click(cx.listener(|view, value: &bool, window, cx| {
                            view.dark = *value;
                            view.sync_material(window, cx)
                        })),
                )
                .child(material_buttons)
                .child(format!("{:?}", self.status))
                .child(
                    tab::TabBar::new("tabs")
                        .selected_index(self.tab)
                        .child(tab::Tab::new().label("输入"))
                        .child(tab::Tab::new().label("选择"))
                        .child(tab::Tab::new().label("日期与颜色"))
                        .child(tab::Tab::new().label("源码行为"))
                        .child(tab::Tab::new().label("手写"))
                        .on_click(cx.listener(|view, value: &usize, _, cx| {
                            view.tab = *value;
                            cx.notify()
                        })),
                )
                .child(theme.border().p(px(16.)).child(content))
                .child(pickers::expander(
                    "expand",
                    "展开详情",
                    self.expanded,
                    theme,
                    "此区域由父视图保存展开状态。",
                    {
                        let entity = cx.entity().downgrade();
                        move |value, _, cx| {
                            let _ = entity.update(cx, |view, cx| {
                                view.expanded = value;
                                cx.notify()
                            });
                        }
                    },
                ))
                .child(
                    wrap_panel(8.)
                        .child(Button::new("dialog").label("打开对话框").on_click(
                            |_, window, cx| {
                                window.open_dialog(cx, |dialog, _, _| {
                                    dialog.title("Fluent GPUI").child("按 Escape 关闭对话框。")
                                });
                            },
                        ))
                        .child(
                            popover::Popover::new("flyout")
                                .trigger(Button::new("open-flyout").label("打开浮出层"))
                                .content(|_, _, _| gpui::div().p(px(16.)).child("浮出内容")),
                        ),
                )
                .child(alert::Alert::info(
                    "info",
                    "控件状态在切换页面和主题后保留。",
                ));
        material::surface(theme, &self.status)
            .id("gallery")
            .overflow_y_scroll()
            .p(px(24.))
            .child(main)
    }
}
fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        fluent_gpui::init(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(860.), px(780.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| Gallery::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .expect("无法创建窗口");
        cx.activate(true);
    });
}
