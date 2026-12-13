# 控件行为复刻

源码基线为 `5ee6148b144d8c4236fae112c350e43730bb3f9b`。全部 Vue 文件的属性、默认表达式、声明事件、公开成员和模板事件入口见 [特性索引](FEATURES.md)，机器可读信息见 [source-contracts.json](specs/source-contracts.json)。索引覆盖 132 个文件、2272 个属性声明。30 处动态宏表达式保留为 unresolved，需要进一步追踪导入对象或运行时生成的公开成员。继承的 API 也需要额外核对。

## 源码与 Rust 对应关系

| 原文件和函数 | Rust 文件和方法 |
| --- | --- |
| CheckBox.vue 的 currentValue、emitState、toggle | selection/check_box.rs 的 value、set_checked、activate |
| CheckBox.vue 的 onKeyDown、onKeyUp、onLostFocus | CheckBoxState 的 key_down、key_up、blur |
| CheckBox.vue 的 resolvedIsChecked watcher | CheckBoxState::source_changed |
| ToggleButton.vue 的 setChecked、onClick、sourceChecked watcher | selection/toggle_button.rs 的 set_checked、activate、source_changed |
| ToggleSwitch.vue 的 setIsOn、源属性 watcher | selection/toggle_switch.rs 的 set_on、source_changed |
| ToggleSwitch.vue 的 onDown/onMove/onUp/onCancel/onLostPointerCapture | pointer_down、pointer_move、pointer_up、pointer_cancel |
| ToggleSwitch.vue 的 onKeyDown/onKeyUp/onBlur | key_down、key_up、blur |

三个控件各自保留状态模型。它们没有共享一个会丢失差异的“布尔切换”实现。

## 已通过源码对照的行为

| 控件 | 对照覆盖 |
| --- | --- |
| CheckBox | 默认未选中，三态 false → true → null → false，非三态下 null 激活为 true，属性写入与用户输入分离，禁用时禁止用户激活但允许程序设置，重复 Space 不重复触发，Space 释放时激活，失焦/禁用取消按键，Enter 无效，外部属性更新不产生状态事件，OneWay 本地覆盖与解除绑定 |
| ToggleButton | 三态循环，非三态下 null 激活为 false，状态事件在 Click 前发出，源绑定确认不重复发状态事件，外部源变化按原 watcher 发出状态事件，禁用时程序仍可设置，重复设置相同值不发事件 |
| ToggleSwitch | IsOn 优先于 modelValue，外部源更新不发事件，程序设置可在禁用时执行，属性/绑定/modelValue/Toggled 顺序，Space 释放、方向键/Home/End、RTL、重复按键与失焦，3px 移动阈值、10px 中点、指针 ID 校验、取消与丢失捕获、一次手势后抑制后续 Click |

## 对照用例如何产生

`selection-fixtures.mjs` 用 Babel AST 找到原 Vue 文件中的处理函数，直接取出函数源码，再通过 Node 的 TypeScript 擦除功能执行。期望值没有由第二份 Rust 算法生成。生成文件记录完整 Vue 文件在换行规范化为 LF 后的 SHA256，以免 Windows 的 CRLF 检出改变对照结果。

27 组用例共 116 次操作。Rust 测试逐操作比较状态、属性通知、绑定写入和语义事件顺序。任何一项不同都会报告控件、场景和步骤。

此运行器用少量对象模拟 ref/computed/watch、DOM 事件、监听器和绑定传输，不运行浏览器或完整 Vue 调度器。它验证的是所选处理函数的状态逻辑与事件轨迹。浏览器级绑定时序、事件重入、真实触摸/指针捕获、声音、动画、辅助功能和视觉一致性尚未因此得到验证。

## 原生接口

`components::CheckBox`、`components::ToggleButton`、`components::ToggleSwitch` 现在指向本项目的实体视图。低层 `controls::checkbox` 等模块仍是 gpui-component 后端。用下面的方式创建本项目视图。

```rust
let checkbox = cx.new(|cx| {
    fluent_gpui::components::CheckBox::new("三态复选框", window, cx)
        .with_state(fluent_gpui::selection::CheckBoxState::new(None, true))
});
let subscription = cx.subscribe(&checkbox, |view, _, event, cx| {
    // event 是 SelectionEvent，父视图可以记录或处理它。
    cx.notify();
});
```

保存 Entity 和 Subscription。用 `entity.update(cx, |control, cx| control.set_checked(value, cx))` 修改程序属性，`source_changed` 用来模拟绑定源发生实际变化。实体视图负责把事件序列发布为 `SelectionEvent`。程序设置和源属性变化使用不同方法。

Gallery 的“源码行为”页展示三态控件、程序设值、禁用输入和最近 16 个事件。该页面替代了用后台布尔控件演示三态的做法。原有后端演示页仍然存在。

## 仍未复刻的特性

| 范围 | 差异 |
| --- | --- |
| CheckBox | Margin、任意内容插槽、控件声音、AnimatedIcon 状态动画、完整 hover/pressed/disabled 资源、可访问性语义和真实触摸事件仍待实现 |
| ToggleButton | 基类 Button 的 ClickMode Press/Hover、命令执行及参数、Flyout、内容模板/过渡、RequestedTheme 等尚未移植。视图目前提供基本鼠标激活和 Space/Enter 释放激活，不能视为完整 Button 行为 |
| ToggleSwitch | Width/MinWidth/Margin、兼容的动态启用属性绑定、本地化标签、压下/拖动动画和触摸指针捕获等尚未完成。GPUI 鼠标适配器以释放点补算移动，模型的指针 ID/cancel 逻辑需在真实平台事件中继续接线 |
| 所有控件 | 尚未完成截图基准比较，也未接入完整 XAML 属性和事件绑定。事件枚举提供语义通知，未实现 Vue/WinUI 的 OriginalEvent、OriginalSource、Handled 和事件重入约定 |
| 其他控件 | 特性索引只记录原版能力。已有 Rust 别名、对应项或简化帮助函数都不因此升级为“特性复刻完成” |

## 验证命令

需要 Node 24.11+ 或兼容版本，以使用 TypeScript 擦除 API。

```sh
npm ci --prefix native/tools
node native/tools/feature-inventory.mjs --check
node native/tools/selection-fixtures.mjs --check
cargo test --locked --lib
cargo check --locked --all-targets
```

源码更新后需重新生成索引和轨迹，并审查差异。不要通过直接修改期望值来掩盖 Rust 的行为偏差。新增控件应继续建立具体属性、状态、事件、视觉和平台交互的验证项。
