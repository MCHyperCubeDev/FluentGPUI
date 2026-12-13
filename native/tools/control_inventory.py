"""Generate the migration inventory from the source Vue component list."""
from pathlib import Path
import argparse

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser()
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
implemented = {
    'StackPanel': 'stack_panel', 'WrapPanel': 'wrap_panel', 'Border': 'Theme::border',
    'Button': 'Theme::button', 'TextBlock': 'Theme::text_block',
    'ProgressBar': 'Theme::progress_bar', 'Frame': 'navigation::Frame',
    'Rectangle': 'layout::rectangle', 'Ellipse': 'layout::ellipse',
    'Canvas': 'layout::canvas / canvas_item', 'ContentPresenter': 'layout::content_presenter',
}
adapted = {
    'InkCanvas':'ink::InkCanvas (mouse drawing, pen pressure/recognition pending)',
    'InkToolbar':'ink::toolbar (undo/redo/clear, pen selection pending)',
    'AppBarButton':'components::AppBarButton', 'AppBarToggleButton':'components::AppBarToggleButton',
    'AppBarSeparator':'layout::separator', 'CommandBar':'containers::command_bar (overflow menu pending)',
    'CommandBarFlyout':'controls::popover / command_bar', 'SplitButton':'containers::SplitButton',
    'ToggleSplitButton':'SplitButton::checked (parent-controlled)', 'SplitView':'containers::split_view (inline mode)',
    'Case':'containers::switch_presenter', 'SwitchPresenter':'containers::switch_presenter',
    'GridView':'containers::grid_view (uniform tracks)', 'ItemsControl':'containers::items_control',
    'ItemsView':'controls::list / containers::grid_view', 'ItemsRepeaterScrollHost':'layout::scroll_viewer',
    'InfoBarPanel':'containers::info_bar_panel', 'LayoutPanel':'containers::layout_panel',
    'Page':'containers::page', 'TeachingTip':'containers::teaching_tip (inline presentation, anchoring pending)',
    'ThemeShadow':'containers::theme_shadow', 'ExpanderBase':'pickers::expander',
    'SystemBackdropElement':'material::apply / surface (Windows native backdrop)',

    'TextBox':'TextBox / input::InputState', 'PasswordBox':'PasswordBox',
    'RichEditBox':'RichEditBox (plain multiline text, formatting commands pending)',
    'CheckBox':'selection::CheckBox (source-derived three-state/event model, see BEHAVIOR.md)', 'ToggleSwitch':'selection::ToggleSwitch (source-derived input model, see BEHAVIOR.md)',
    'RadioButton':'RadioButton', 'RadioButtons':'RadioButtons', 'Slider':'Slider',
    'ComboBox':'ComboBox / SelectState', 'NumberBox':'NumberBox (numeric validation belongs to the view)',
    'DatePicker':'DatePicker', 'CalendarDatePicker':'date_picker::DatePicker', 'CalendarView':'CalendarView',
    'ColorPicker':'ColorPicker', 'ToggleButton':'selection::ToggleButton (source-derived checked state, inherited Button behavior incomplete)', 'DropDownButton':'DropDownButton',
    'HyperlinkButton':'HyperlinkButton', 'ListView':'ListView / ListDelegate',
    'ListBox':'list::List / ListDelegate', 'TableView':'TableView / TableDelegate',
    'TreeView':'TreeView / TreeState', 'ItemContainer':'ItemContainer',
    'TabView':'TabView (close/reorder/window detach pending)', 'TabViewItem':'TabViewItem',
    'Pivot':'tab::TabBar', 'PivotItem':'tab::Tab', 'SelectorBar':'tab::TabBar', 'SelectorBarItem':'tab::Tab',
    'BreadcrumbBar':'BreadcrumbBar', 'BreadcrumbBarItem':'BreadcrumbBarItem',
    'MenuFlyout':'MenuFlyout', 'MenuBar':'MenuBar', 'ContentDialog':'ContentDialog / WindowExt',
    'Flyout':'Flyout', 'Popup':'popover::Popover', 'ToolTip':'ToolTip',
    'InfoBar':'InfoBar', 'PersonPicture':'PersonPicture', 'ProgressRing':'ProgressRing',
    'RichTextBlock':'RichTextBlock (HTML/Markdown renderer)', 'TitleBar':'TitleBar',
    'Grid':'layout::grid (uniform tracks, definitions/spans pending)',
    'ScrollViewer':'layout::scroll_viewer', 'ScrollView':'layout::scroll_viewer',
    'Expander':'pickers::expander', 'Rating':'pickers::rating', 'PagerControl':'pickers::pager',
    'PipsPager':'pickers::pager (numbered presentation)', 'TimePicker':'pickers::time_picker (24h stepping)',
    'InfoBadge':'pickers::info_badge', 'Image':'components::image', 'PathIcon':'components::path_icon',
    'SvgImageSource':'gpui::svg', 'Chart':'controls::chart (native chart types, Vue options not mapped)',
    'FontIcon':'GPUI text elements with a caller-supplied font',
    'BitmapIcon':'gpui::img (tint pending)', 'ImageIcon':'gpui::img', 'BitmapImage':'gpui::img',
    'NavigationView':'controls::sidebar (WinUI pane modes pending)',
    'ScrollBar':'controls::scroll', 'AnnotatedScrollBar':'controls::scroll (annotations pending)',
    'VirtualizingUniformGrid':'gpui::uniform_list (row virtualization, grid adapter pending)',
    'ItemsRepeater':'gpui::uniform_list (recycling/layout compatibility pending)',
    'SettingsCard':'controls::setting (WinUI property mapping pending)',
}
lines = ['# 控件移植清单', '',
    '此文件由 `python3 native/tools/control_inventory.py` 生成。', '',
    '“原生基础”表示存在直接实现。“原生对应项”表示使用 GPUI 或 gpui-component 的 Rust API，尚未达到原 Vue API、XAML 属性与所有交互的兼容性。',
    '“待移植”表示当前没有实现，不能按完成计数。所有图形交互仍需桌面验收。', '',
    '| Vue 控件 | 当前状态 | Rust 入口或差异 |', '| --- | --- | --- |']
counts = [0, 0, 0]
for path in sorted((root/'src/components').glob('*.vue')):
    name = path.stem
    if name in implemented:
        state, entry, index = '原生基础', implemented[name], 0
    elif name in adapted:
        state, entry, index = '原生对应项', adapted[name], 1
    else:
        state, entry, index = '待移植', '—', 2
    counts[index] += 1
    lines.append(f'| {name} | {state} | {entry} |')
lines += ['', f'共 {sum(counts)} 个 Vue 文件。原生基础 {counts[0]}，原生对应项 {counts[1]}，待移植 {counts[2]}。', '']
output = '\n'.join(lines)
file = root/'native/CONTROLS.md'
if args.check:
    if not file.exists() or file.read_text() != output:
        raise SystemExit('Control inventory is stale. Run python3 native/tools/control_inventory.py')
else:
    file.write_text(output)
print(lines[-2])
