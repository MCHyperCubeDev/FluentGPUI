# 控件移植清单

此文件由 `python3 native/tools/control_inventory.py` 生成。

“原生基础”表示存在直接实现。“原生对应项”表示使用 GPUI 或 gpui-component 的 Rust API，尚未达到原 Vue API、XAML 属性与所有交互的兼容性。
“待移植”表示当前没有实现，不能按完成计数。所有图形交互仍需桌面验收。

| Vue 控件 | 当前状态 | Rust 入口或差异 |
| --- | --- | --- |
| AnimatedIcon | 待移植 | — |
| AnimatedVisualPlayer | 待移植 | — |
| AnnotatedScrollBar | 原生对应项 | controls::scroll (annotations pending) |
| AppBarButton | 原生对应项 | components::AppBarButton |
| AppBarSeparator | 原生对应项 | layout::separator |
| AppBarToggleButton | 原生对应项 | components::AppBarToggleButton |
| AutoSuggestBox | 待移植 | — |
| BitmapIcon | 原生对应项 | gpui::img (tint pending) |
| BitmapImage | 原生对应项 | gpui::img |
| Border | 原生基础 | Theme::border |
| BreadcrumbBar | 原生对应项 | BreadcrumbBar |
| BreadcrumbBarItem | 原生对应项 | BreadcrumbBarItem |
| Button | 原生基础 | Theme::button |
| CalendarDatePicker | 原生对应项 | date_picker::DatePicker |
| CalendarView | 原生对应项 | CalendarView |
| Canvas | 原生基础 | layout::canvas / canvas_item |
| CaptureElement | 待移植 | — |
| Case | 原生对应项 | containers::switch_presenter |
| Chart | 原生对应项 | controls::chart (native chart types, Vue options not mapped) |
| CheckBox | 原生对应项 | selection::CheckBox (source-derived three-state/event model, see BEHAVIOR.md) |
| ColorPicker | 原生对应项 | ColorPicker |
| ColumnDefinition | 待移植 | — |
| ComboBox | 原生对应项 | ComboBox / SelectState |
| CommandBar | 原生对应项 | containers::command_bar (overflow menu pending) |
| CommandBarFlyout | 原生对应项 | controls::popover / command_bar |
| ContentDialog | 原生对应项 | ContentDialog / WindowExt |
| ContentPresenter | 原生基础 | layout::content_presenter |
| CopyFeedbackIcon | 待移植 | — |
| DatePicker | 原生对应项 | DatePicker |
| DateTimePickerFlyout | 待移植 | — |
| DesignResourceTable | 待移植 | — |
| DropDownButton | 原生对应项 | DropDownButton |
| Ellipse | 原生基础 | layout::ellipse |
| Expander | 原生对应项 | pickers::expander |
| ExpanderBase | 原生对应项 | pickers::expander |
| FlipView | 待移植 | — |
| Flyout | 原生对应项 | Flyout |
| FlyoutAnimation | 待移植 | — |
| FocusVisual | 待移植 | — |
| FontIcon | 原生对应项 | GPUI text elements with a caller-supplied font |
| Frame | 原生基础 | navigation::Frame |
| Grid | 原生对应项 | layout::grid (uniform tracks, definitions/spans pending) |
| GridColumnDefinitions | 待移植 | — |
| GridDefinitions | 待移植 | — |
| GridRowDefinitions | 待移植 | — |
| GridView | 原生对应项 | containers::grid_view (uniform tracks) |
| HyperlinkButton | 原生对应项 | HyperlinkButton |
| IconSourceElement | 待移植 | — |
| Image | 原生对应项 | components::image |
| ImageIcon | 原生对应项 | gpui::img |
| InfoBadge | 原生对应项 | pickers::info_badge |
| InfoBar | 原生对应项 | InfoBar |
| InfoBarPanel | 原生对应项 | containers::info_bar_panel |
| InkCanvas | 原生对应项 | ink::InkCanvas (mouse drawing, pen pressure/recognition pending) |
| InkToolbar | 原生对应项 | ink::toolbar (undo/redo/clear, pen selection pending) |
| InkToolbarToolButton | 待移植 | — |
| ItemContainer | 原生对应项 | ItemContainer |
| ItemsControl | 原生对应项 | containers::items_control |
| ItemsRepeater | 原生对应项 | gpui::uniform_list (recycling/layout compatibility pending) |
| ItemsRepeaterScrollHost | 原生对应项 | layout::scroll_viewer |
| ItemsView | 原生对应项 | controls::list / containers::grid_view |
| LayoutPanel | 原生对应项 | containers::layout_panel |
| ListBox | 原生对应项 | list::List / ListDelegate |
| ListView | 原生对应项 | ListView / ListDelegate |
| MediaPlayerElement | 待移植 | — |
| MediaTransportControls | 待移植 | — |
| MenuBar | 原生对应项 | MenuBar |
| MenuBarItem | 待移植 | — |
| MenuFlyout | 原生对应项 | MenuFlyout |
| NavigationView | 原生对应项 | controls::sidebar (WinUI pane modes pending) |
| NumberBox | 原生对应项 | NumberBox (numeric validation belongs to the view) |
| Page | 原生对应项 | containers::page |
| PagerControl | 原生对应项 | pickers::pager |
| ParallaxView | 待移植 | — |
| PasswordBox | 原生对应项 | PasswordBox |
| PathIcon | 原生对应项 | components::path_icon |
| PersonPicture | 原生对应项 | PersonPicture |
| PickerColumn | 待移植 | — |
| PipsPager | 原生对应项 | pickers::pager (numbered presentation) |
| Pivot | 原生对应项 | tab::TabBar |
| PivotItem | 原生对应项 | tab::Tab |
| Popup | 原生对应项 | popover::Popover |
| ProgressBar | 原生基础 | Theme::progress_bar |
| ProgressRing | 原生对应项 | ProgressRing |
| RadialGradientBrush | 待移植 | — |
| RadioButton | 原生对应项 | RadioButton |
| RadioButtons | 原生对应项 | RadioButtons |
| Rating | 原生对应项 | pickers::rating |
| Rectangle | 原生基础 | layout::rectangle |
| RefreshContainer | 待移植 | — |
| RefreshVisualizer | 待移植 | — |
| RelativePanel | 待移植 | — |
| RepeatButton | 待移植 | — |
| RichEditBox | 原生对应项 | RichEditBox (plain multiline text, formatting commands pending) |
| RichTextBlock | 原生对应项 | RichTextBlock (HTML/Markdown renderer) |
| RichTextBlockOverflow | 待移植 | — |
| RowDefinition | 待移植 | — |
| ScrollBar | 原生对应项 | controls::scroll |
| ScrollView | 原生对应项 | layout::scroll_viewer |
| ScrollViewer | 原生对应项 | layout::scroll_viewer |
| SelectorBar | 原生对应项 | tab::TabBar |
| SelectorBarItem | 原生对应项 | tab::Tab |
| SemanticZoom | 待移植 | — |
| SettingsCard | 原生对应项 | controls::setting (WinUI property mapping pending) |
| Slider | 原生对应项 | Slider |
| SplitButton | 原生对应项 | containers::SplitButton |
| SplitView | 原生对应项 | containers::split_view (inline mode) |
| StackPanel | 原生基础 | stack_panel |
| SvgImageSource | 原生对应项 | gpui::svg |
| SwipeControl | 待移植 | — |
| SwitchPresenter | 原生对应项 | containers::switch_presenter |
| SymbolIcon | 待移植 | — |
| SystemBackdropElement | 原生对应项 | material::apply / surface (Windows native backdrop) |
| TabView | 原生对应项 | TabView (close/reorder/window detach pending) |
| TabViewItem | 原生对应项 | TabViewItem |
| TableView | 原生对应项 | TableView / TableDelegate |
| TeachingTip | 原生对应项 | containers::teaching_tip (inline presentation, anchoring pending) |
| TextBlock | 原生基础 | Theme::text_block |
| TextBox | 原生对应项 | TextBox / input::InputState |
| ThemeShadow | 原生对应项 | containers::theme_shadow |
| TimePicker | 原生对应项 | pickers::time_picker (24h stepping) |
| TitleBar | 原生对应项 | TitleBar |
| ToggleButton | 原生对应项 | selection::ToggleButton (source-derived checked state, inherited Button behavior incomplete) |
| ToggleSplitButton | 原生对应项 | SplitButton::checked (parent-controlled) |
| ToggleSwitch | 原生对应项 | selection::ToggleSwitch (source-derived input model, see BEHAVIOR.md) |
| ToolTip | 原生对应项 | ToolTip |
| ToolTipService | 待移植 | — |
| TreeView | 原生对应项 | TreeView / TreeState |
| VariableSizedWrapGrid | 待移植 | — |
| Viewbox | 待移植 | — |
| VirtualizingUniformGrid | 原生对应项 | gpui::uniform_list (row virtualization, grid adapter pending) |
| WrapPanel | 原生基础 | wrap_panel |

共 132 个 Vue 文件。原生基础 11，原生对应项 87，待移植 34。
