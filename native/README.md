# FluentGPUI 原生控件库

逐项进度见 [控件清单](CONTROLS.md)，材质能力与限制见 [Windows 材质](MATERIALS.md)。当前迁移尚未完成。源码特性见 [FEATURES](FEATURES.md)，逐项行为复刻与对照测试见 [BEHAVIOR](BEHAVIOR.md)。

在仓库根目录使用支持 Rust 2024 的近期稳定版工具链。GPUI 0.2.2 使用原生窗口，运行示例需要图形会话。Linux 需要 Vulkan 驱动、字体、X11 或 Wayland 环境及开发库（包括 libxkbcommon-dev 和 libxkbcommon-x11-dev）。显示中文需要中文字体。

```sh
cargo check --locked --all-targets
cargo test --locked --lib
cargo run --locked --example gallery
```

示例的“源码行为”页展示 CheckBox、ToggleButton 和 ToggleSwitch 的本项目实现及事件日志。检查三态循环、禁用时的用户输入、程序设值和 Space 释放行为。具体覆盖范围及尚未实现的特性见 [BEHAVIOR](BEHAVIOR.md)。

## 从 Vue 迁移

| 原控件或资源 | Rust 入口 |
| --- | --- |
| 主题资源 | `Theme::LIGHT`、`Theme::DARK`，颜色为 0xRRGGBBAA |
| StackPanel、WrapPanel | `stack_panel(Orientation::Vertical, 12.)`、`wrap_panel(8.)` |
| Border、TextBlock | `theme.border()`、`theme.text_block("标题", TextStyle::Title)` |
| Button | `theme.button("save", "保存").style(ButtonStyle::Accent)` |
| ToggleSwitch | `theme.toggle_switch("dark", "深色模式", dark)` |
| ProgressBar | `theme.progress_bar(value, 0., 100.)` |

父视图持有状态，在 `cx.listener` 中修改后调用 `cx.notify()`。在同一作用域中给交互控件分配稳定且唯一的 ID。布局、尺寸、间距和滚动使用 GPUI 的样式方法。主题按值传递，可在局部子树中替换。参见 [gallery.rs](examples/gallery.rs)。

## XAML 子集

用 `Xaml::parse` 解析一次并保存到视图，在每次渲染时调用 `markup.render(scope, theme, dispatch)`。每个实例使用独立的 scope。Button 的 Click 名称由 dispatch 映射到 Rust 事件处理函数。参见 [sample.xaml](examples/sample.xaml)。

支持 StackPanel 的 Orientation、Spacing，TextBlock 的 Text，Button 的 Content 和 Click。两个叶节点也可直接写文本。其他控件和属性会返回解析错误。尚未迁移数据绑定、资源字典、复杂导航、弹层、媒体、宿主适配和其余 Vue 控件。当前交互示例以鼠标为主，键盘焦点和辅助功能仍需补充。

## 原生控件后端

在启动时调用 `fluent_gpui::init(cx)`，并用 `controls::Root` 包裹每个窗口视图。应用使用 `Application::new().with_assets(controls::Assets)` 加载原生控件需要的图标。调用 `Theme::apply` 更新全局 Fluent 配色。

`components` 提供 WinUI 名称的对应项，`controls` 提供底层原生模块。两者使用 Rust API，不能直接接收原 Vue 的全部属性或完整 XAML。文本框、密码框和多行输入的 Entity 应保存在父视图，避免每次 render 重建而丢失选区、输入法和撤销状态。新增的底层控件尚未接入 XAML 子集解析器。

例如，创建 `cx.new(|cx| controls::TextBox::state(window, cx))`，渲染 `controls::TextBox::view(&state)`，用 `cx.subscribe` 订阅 `controls::input::InputEvent`。滑块、日期、颜色、列表、表格和树也通过各自 State 与事件类型保存状态。

Gallery 提供输入、选择、日期与颜色、源码行为和手写五个页面，并展示分页、评分、时间、展开区域、对话框和浮出层。状态会保留到切换回原页面。材质选择显示宿主调用结果，方便区分生效和回退。

原 Vue 源码、npm 包及构建流程保持独立。
