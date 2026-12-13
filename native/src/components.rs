//! WinUI names for available native counterparts.
//!
//! These aliases use gpui-component's Rust APIs and event types. They do not
//! promise WinUI property or XAML compatibility. See the per-control inventory.
pub use crate::containers::{
    SplitButton, command_bar, grid_view, items_control, split_view, switch_presenter, theme_shadow,
};
pub use crate::controls::alert::Alert as InfoBar;
pub use crate::controls::avatar::Avatar as PersonPicture;
pub use crate::controls::breadcrumb::{
    Breadcrumb as BreadcrumbBar, BreadcrumbItem as BreadcrumbBarItem,
};
pub use crate::controls::button::Button as AppBarButton;
pub use crate::controls::button::Toggle as AppBarToggleButton;
pub use crate::controls::button::{Button, DropdownButton as DropDownButton};
pub use crate::controls::calendar::{Calendar as CalendarView, CalendarEvent, CalendarState};
pub use crate::controls::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
pub use crate::controls::date_picker::{DatePicker, DatePickerEvent, DatePickerState};
pub use crate::controls::dialog::Dialog as ContentDialog;
pub use crate::controls::input::{
    InputEvent, InputState, NumberInput as NumberBox, NumberInputEvent,
};
pub use crate::controls::link::Link as HyperlinkButton;
pub use crate::controls::list::{
    List as ListView, ListDelegate, ListEvent, ListItem as ItemContainer, ListState,
};
pub use crate::controls::menu::{AppMenuBar as MenuBar, PopupMenu as MenuFlyout, PopupMenuItem};
pub use crate::controls::popover::Popover as Flyout;
pub use crate::controls::radio::{Radio as RadioButton, RadioGroup as RadioButtons};
pub use crate::controls::select::{
    SearchableVec, Select as ComboBox, SelectDelegate, SelectEvent, SelectState,
};
pub use crate::controls::slider::{Slider, SliderEvent, SliderState};
pub use crate::controls::spinner::Spinner as ProgressRing;
pub use crate::controls::tab::{Tab as TabViewItem, TabBar as TabView};
pub use crate::controls::table::{
    Column, Table as TableView, TableDelegate, TableEvent, TableState,
};
pub use crate::controls::text::TextView as RichTextBlock;
pub use crate::controls::tooltip::Tooltip as ToolTip;
pub use crate::controls::tree::{Tree as TreeView, TreeEntry, TreeItem, TreeState};
pub use crate::controls::{PasswordBox, RichEditBox, TextBox};
pub use crate::layout::{
    canvas, canvas_item, content_presenter, ellipse, grid, rectangle, scroll_viewer, separator,
};
pub use crate::material::{AcrylicBrush, Backdrop, BackdropStatus};
pub use crate::navigation::Frame;
pub use crate::pickers::{Time, expander, info_badge, pager, rating, time_picker};
pub use gpui::{img as image, svg as path_icon};
pub use gpui_component::TitleBar;

pub use crate::selection::{
    CheckBox, CheckBoxState, CheckedState, SelectionEvent, SwitchKey, ToggleButton,
    ToggleButtonState, ToggleSwitch, ToggleSwitchState,
};
