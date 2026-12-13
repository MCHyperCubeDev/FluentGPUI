# 原 Vue 控件特性索引

源码基线提交为 `5ee6148b144d8c4236fae112c350e43730bb3f9b`，共 132 个 Vue 文件。

此索引由 AST 提取，记录源码中声明的属性、默认表达式、事件、公开成员和模板输入处理器。默认值为源码表达式，不能全部视为运行时解析结果。继承属性、导入的属性对象、运行时绑定和具体状态机需继续人工核对。此索引不代表 Rust 已复刻这些特性。

重新生成需执行 `npm ci --prefix native/tools` 与 `node native/tools/feature-inventory.mjs`。用 `--check` 检查源码与索引是否一致。

## AnimatedIcon

源码 [src/components/AnimatedIcon.vue](../src/components/AnimatedIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Source | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| FallbackIconSource | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Foreground | `String` | `''` |
| MirroredWhenRightToLeft | `[Boolean, String]` | `false` |
| FlowDirection | `String` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| IsHitTestVisible | `[Boolean, String]` | `true` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `update:Source`、`update:FallbackIconSource`、`update:Foreground`、`update:MirroredWhenRightToLeft`。

公开成员为 `Source`、`FallbackIconSource`、`Foreground`、`MirroredWhenRightToLeft`、`Element`、`$el`。

## AnimatedVisualPlayer

源码 [src/components/AnimatedVisualPlayer.vue](../src/components/AnimatedVisualPlayer.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Source | `[String, Object]` | `null` |
| FallbackContent | `[String, Object]` | `null` |
| AutoPlay | `Boolean` | `true` |
| AnimationOptimization | `String` | `'Latency'` |
| PlaybackRate | `Number` | `1` |
| Stretch | `String` | `'Uniform'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |

声明事件为 无静态声明。

公开成员为 `Diagnostics`、`Duration`、`IsAnimatedVisualLoaded`、`IsPlaying`、`ProgressObject`、`Pause`、`PlayAsync`、`Resume`、`SetProgress`、`Stop`、`rootRef`。

## AnnotatedScrollBar

源码 [src/components/AnnotatedScrollBar.vue](../src/components/AnnotatedScrollBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Labels | `readonly AnnotatedScrollBarLabel[] \| string` | 未显式声明 |
| LabelTemplate | `((Label: AnnotatedScrollBarLabel) => unknown) \| object \| string` | 未显式声明 |
| DetailLabelTemplate | `object \| string` | 未显式声明 |
| SmallChange | `number \| string` | 未显式声明 |
| Width | `number \| string` | 未显式声明 |
| Height | `number \| string` | 未显式声明 |
| MinWidth | `number \| string` | 未显式声明 |
| MaxWidth | `number \| string` | 未显式声明 |
| MinHeight | `number \| string` | 未显式声明 |
| MaxHeight | `number \| string` | 未显式声明 |
| Margin | `number \| string` | 未显式声明 |
| HorizontalAlignment | `string` | 未显式声明 |
| VerticalAlignment | `string` | 未显式声明 |
| Visibility | `string` | 未显式声明 |
| IsEnabled | `boolean \| string` | `true` |
| Scrolling | `string` | 未显式声明 |
| DetailLabelRequested | `string` | 未显式声明 |
| ScrollUpLabel | `string` | 未显式声明 |
| ScrollDownLabel | `string` | 未显式声明 |

声明事件为 `Scrolling`、`DetailLabelRequested`。

公开成员为 `ScrollController`、`Labels`、`SmallChange`。

模板事件处理器包括 `focus` → `soundFocus`、`Click` → `step(-1)`、`pointerenter` → `preview($event)`、`pointerdown` → `start`、`pointermove` → `move`、`pointerleave` → `detail = undefined`、`pointerup` → `end`、`pointercancel` → `end`、`lostpointercapture` → `end`、`keydown` → `key`、`Click` → `step(1)`。

## AppBarButton

源码 [src/components/AppBarButton.vue](../src/components/AppBarButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Label | `String` | `undefined` |
| Icon | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Content | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Command | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| CommandParameter | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Flyout | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| IsCompact | `[Boolean, String]` | `undefined` |
| LabelPosition | `String` | `'Default'` |
| DynamicOverflowOrder | `[Number, String]` | `0` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |
| AllowFocusOnInteraction | `[Boolean, String]` | `undefined` |
| AllowFocusWhenDisabled | `[Boolean, String]` | `false` |
| KeyboardAccelerators | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| KeyboardAcceleratorTextOverride | `String` | `''` |
| KeyboardAcceleratorPlacementMode | `String` | `'Hidden'` |
| Background | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Foreground | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| BorderBrush | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| BorderThickness | `[Number, String]` | `undefined` |
| CornerRadius | `[Number, String]` | `undefined` |
| Padding | `[Number, String]` | `undefined` |
| Margin | `[Number, String]` | `undefined` |
| Width | `[Number, String]` | `undefined` |
| Height | `[Number, String]` | `undefined` |
| MinWidth | `[Number, String]` | `0` |
| MinHeight | `[Number, String]` | `0` |
| MaxWidth | `[Number, String]` | `undefined` |
| MaxHeight | `[Number, String]` | `undefined` |
| FontFamily | `String` | `undefined` |
| FontWeight | `[Number, String]` | `undefined` |
| FontSize | `[Number, String]` | `undefined` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Top'` |
| HorizontalContentAlignment | `String` | `'Center'` |
| VerticalContentAlignment | `String` | `'Center'` |
| FlowDirection | `String` | `'LeftToRight'` |
| Style | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| AutomationProperties.Name | `String` | `''` |
| ToolTipService.ToolTip | `null as unknown as PropType<unknown>` | `undefined as unknown` |

声明事件为 `Click`、`PointerEntered`、`PointerExited`、`PointerPressed`、`PointerReleased`、`PointerMoved`、`PointerCanceled`、`PointerCaptureLost`、`KeyDown`、`KeyUp`、`GotFocus`、`LostFocus`、`update:Label`、`update:Icon`、`update:Content`、`update:Command`、`update:CommandParameter`、`update:Flyout`、`update:IsCompact`、`update:LabelPosition`、`update:DynamicOverflowOrder`、`update:IsEnabled`、`update:IsTabStop`、`update:Visibility`、`update:AllowFocusOnInteraction`、`update:AllowFocusWhenDisabled`、`update:KeyboardAccelerators`、`update:KeyboardAcceleratorTextOverride`、`update:KeyboardAcceleratorPlacementMode`、`update:Background`、`update:Foreground`、`update:BorderBrush`、`update:BorderThickness`、`update:CornerRadius`、`update:Padding`、`update:Margin`、`update:Width`、`update:Height`、`update:MinWidth`、`update:MinHeight`、`update:MaxWidth`、`update:MaxHeight`、`update:FontFamily`、`update:FontWeight`、`update:FontSize`、`update:HorizontalAlignment`、`update:VerticalAlignment`、`update:HorizontalContentAlignment`、`update:VerticalContentAlignment`、`update:FlowDirection`、`update:Style`、`update:AutomationProperties.Name`、`update:ToolTipService.ToolTip`。

公开成员为 `xamlControlIdentityKey`、`Name`、`IsInOverflow`、`Label`、`IsEnabled`、`ActualWidth`、`ActualHeight`、`Focus`、`$el`。

模板事件处理器包括 `click` → `onClick`、`pointerenter` → `onPointerEnter`、`pointerleave` → `onPointerLeave`、`pointerdown` → `onPointerDown`、`pointermove` → `onPointerMove`、`pointerup` → `onPointerUp`、`pointercancel` → `onPointerCancel`、`lostpointercapture` → `onCaptureLost`、`keydown` → `onButtonKeyDown`、`keyup` → `onButtonKeyUp`、`focus` → `sound.focus($event); onFocus($event)`、`blur` → `onBlur`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## AppBarSeparator

源码 [src/components/AppBarSeparator.vue](../src/components/AppBarSeparator.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| UseLayoutRounding | `[Boolean, String]` | `true` |
| IsCompact | `[Boolean, String]` | `undefined` |
| DynamicOverflowOrder | `[Number, String]` | `0` |
| IsTabStop | `[Boolean, String]` | `false` |
| Visibility | `String` | `'Visible'` |
| IsEnabled | `[Boolean, String]` | `true` |
| Foreground | 未显式声明 | `undefined` |
| Padding | `[String, Number]` | `undefined` |
| Margin | `[String, Number]` | `undefined` |
| Width | `[String, Number]` | `undefined` |
| Height | `[String, Number]` | `undefined` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `undefined` |
| MaxHeight | `[String, Number]` | `undefined` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |

声明事件为 `update:IsCompact`、`update:DynamicOverflowOrder`、`update:IsTabStop`、`update:Visibility`、`update:IsEnabled`、`update:Foreground`、`update:Padding`、`update:Margin`、`update:Width`、`update:Height`、`update:MinWidth`、`update:MinHeight`、`update:MaxWidth`、`update:MaxHeight`、`update:HorizontalAlignment`、`update:VerticalAlignment`。

公开成员为 `Name`、`IsInOverflow`、`$el`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## AppBarToggleButton

源码 [src/components/AppBarToggleButton.vue](../src/components/AppBarToggleButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsChecked | `[Boolean, String]` | `false` |
| IsThreeState | `[Boolean, String]` | `false` |

声明事件为 `Click`、`Checked`、`Unchecked`、`Indeterminate`、`update:IsChecked`、`update:IsThreeState`。

公开成员为 `xamlControlIdentityKey`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## AutoSuggestBox

源码 [src/components/AutoSuggestBox.vue](../src/components/AutoSuggestBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| RequestedTheme | `string` | 未显式声明 |
| Text | `string` | `''` |
| PlaceholderText | `string` | `''` |
| Header | `unknown` | `() => ''` |
| HeaderTemplate | `unknown` | `undefined` |
| Description | `string` | `''` |
| QueryIcon | `string \| VNode` | `''` |
| ItemsSource | `Suggestion[] \| string` | `() => []` |
| ItemTemplate | `unknown` | `undefined` |
| ItemTemplateSelector | `unknown` | `undefined` |
| DisplayMemberPath | `string` | `''` |
| TextMemberPath | `string` | `''` |
| UpdateTextOnSelect | `boolean \| string` | `true` |
| IsSuggestionListOpen | `boolean \| string` | `false` |
| MaxSuggestionListHeight | `number \| string` | `300` |
| AutoMaximizeSuggestionArea | `boolean \| string` | `false` |
| DesiredCandidateWindowAlignment | `string` | `'BottomEdge'` |
| LightDismissOverlayMode | `string` | `'Auto'` |
| TextBoxStyle | `unknown \| null` | `undefined` |
| KeepInteriorCornersSquare | `boolean \| string` | `false` |
| IsEnabled | `boolean \| string` | `true` |
| Width | `number \| string` | `''` |

声明事件为 `update:Text`、`update:IsSuggestionListOpen`、`TextChanged`、`SuggestionChosen`、`QuerySubmitted`。

公开成员为 `Text`、`ItemsSource`、`IsSuggestionListOpen`、`ItemTemplate`、`ItemTemplateSelector`、`DisplayMemberPath`、`Header`、`HeaderTemplate`、`Description`、`Element`、`Focus`。

模板事件处理器包括 `focus` → `soundFocus`、`pointerdown` → `onPopupPointerDown`、`click` → `onSuggestionClick(index)`。

## BitmapIcon

源码 [src/components/BitmapIcon.vue](../src/components/BitmapIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| UriSource | `String` | `null` |
| ShowAsMonochrome | `[Boolean, String]` | `true` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## BitmapImage

源码 [src/components/BitmapImage.vue](../src/components/BitmapImage.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| UriSource | `[String, Object]` | `''` |
| AutoPlay | `[Boolean, String]` | `true` |
| DecodePixelWidth | `[Number, String]` | `0` |
| DecodePixelHeight | `[Number, String]` | `0` |
| DecodePixelType | `String` | `'Physical'` |

声明事件为 `ImageOpened`、`ImageFailed`。

公开成员为 无可静态解析的公开成员。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## Border

源码 [src/components/Border.vue](../src/components/Border.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Background | `[String, Object]` | `''` |
| BackgroundSizing | `String` | `'InnerBorderEdge'` |
| BorderBrush | `[String, Object]` | `''` |
| BorderThickness | `[String, Number]` | `0` |
| CornerRadius | `[String, Number]` | `0` |
| Padding | `[String, Number]` | `0` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| IsHitTestVisible | `[String, Boolean]` | `true` |
| Opacity | `[String, Number]` | `1` |
| Translation | `[String, Object]` | `() => ({ X: 0, Y: 0, Z: 0 })` |
| Shadow | `[String, Object]` | `null` |

声明事件为 `Loaded`、`update:Translation`、`update:Shadow`。

公开成员为 `Translation`、`Shadow`、`Element`。

## BreadcrumbBar

源码 [src/components/BreadcrumbBar.vue](../src/components/BreadcrumbBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[String, Array, Object]` | `null` |
| ItemTemplate | `[String, Object, Function]` | `undefined` |
| IsEnabled | `[String, Boolean]` | `true` |
| FlowDirection | `String` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |

声明事件为 `ItemClicked`、`update:ItemsSource`、`update:ItemTemplate`、`update:IsEnabled`、`update:FlowDirection`。

公开成员为 `Element`、`ItemsSource`、`ItemTemplate`、`IsEnabled`、`FlowDirection`、`Focus`。

模板事件处理器包括 `focus` → `soundFocus`、`focusout` → `onFocusOut`。

## BreadcrumbBarItem

源码 [src/components/BreadcrumbBarItem.vue](../src/components/BreadcrumbBarItem.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `undefined` |
| ContentTemplate | `null` | `undefined` |
| IsEnabled | `[Boolean, String]` | `true` |
| FlowDirection | `String` | `''` |
| Background | `[String, Object]` | `''` |
| BorderBrush | `[String, Object]` | `''` |
| BorderThickness | `[String, Number]` | `0` |
| Foreground | `[String, Object]` | `''` |
| FontFamily | `String` | `''` |
| FontSize | `[String, Number]` | `''` |
| FontWeight | `[String, Number]` | `'Normal'` |
| CornerRadius | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Center'` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Center'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Visibility | `String` | `'Visible'` |
| IsTabStop | `[Boolean, String]` | `true` |

声明事件为 `GotFocus`、`KeyDown`、`update:Content`、`update:ContentTemplate`、`update:IsEnabled`、`update:FlowDirection`。

公开成员为 `Element`、`Content`、`ContentTemplate`、`IsEnabled`、`FlowDirection`、`Focus`。

模板事件处理器包括 `focusin` → `onGotFocus`、`keydown` → `onKeyDown`、`pointerenter` → `onPointerEnter`、`pointermove` → `onPointerEnter`、`pointerleave` → `clearPointer`、`pointerdown` → `onPointerDown`、`pointerup` → `onPointerUp`、`pointercancel` → `clearPointer`、`lostpointercapture` → `clearPointer`、`click` → `onAccessibleClick`。

## Button

源码 [src/components/Button.vue](../src/components/Button.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Style | `String` | `''` |
| RequestedTheme | `String` | `'Default'` |
| Content | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| ContentTemplate | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| ContentTransitions | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| ClickMode | `String` | `'Release'` |
| IsTabStop | `[Boolean, String]` | `true` |
| Command | `[Object, String]` | `undefined` |
| CommandParameter | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Flyout | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| IsEnabled | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |
| Background | `[String, Object]` | `''` |
| TemplateStateBackgrounds | `Object as PropType<Partial<Record<'PointerOver' \| 'Pressed' \| 'Disabled', unknown>>>` | `undefined` |
| BackgroundSizing | `String` | `''` |
| Foreground | `String` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| HorizontalContentAlignment | `String` | `''` |
| VerticalContentAlignment | `String` | `''` |
| FontFamily | `String` | `''` |
| FontWeight | `String` | `''` |
| FontSize | `[String, Number]` | `''` |
| UseSystemFocusVisuals | `[Boolean, String]` | `true` |
| FocusVisualMargin | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `''` |

声明事件为 `Click`、`GotFocus`、`LostFocus`、`KeyDown`、`KeyUp`、`ContextRequested`、`PointerEntered`、`PointerExited`、`PointerMoved`、`PointerPressed`、`PointerReleased`、`PointerCanceled`、`PointerCaptureLost`。

公开成员为 `Element`、`Flyout`、`IsEnabled`、`RequestedTheme`、`Name`、`Content`、`ContentTemplate`、`ContentTransitions`、`Command`、`CommandParameter`、`IsPressed`、`IsPointerOver`、`Focus`。

模板事件处理器包括 `click` → `onNativeClick`、`pointerenter` → `onPointerEntered`、`pointerleave` → `onPointerExited`、`pointerdown` → `onPointerPressed`、`pointermove` → `onPointerMoved`、`pointerup` → `onPointerReleased`、`pointercancel` → `onPointerCanceled`、`lostpointercapture` → `onPointerCaptureLost`、`keydown` → `onKeyDown`、`keyup` → `onKeyUp`、`focusout` → `onLostFocus`、`contextmenu` → `onContextRequested`、`focus` → `onGotFocus`。

## CalendarDatePicker

源码 [src/components/CalendarDatePicker.vue](../src/components/CalendarDatePicker.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| CalendarIdentifier | `String` | `'GregorianCalendar'` |
| CalendarViewStyle | `[String, Object]` | `null` |
| Date | `[globalThis.Date, String]` | `undefined` |
| DateFormat | `String` | `'shortdate'` |
| DayOfWeekFormat | `String` | `'{dayofweek.abbreviated(2)}'` |
| Description | `null` | `''` |
| DisplayMode | `String` | `'Month'` |
| FirstDayOfWeek | `String` | `'Sunday'` |
| Header | `null` | `''` |
| HeaderPlacement | `String` | `'Top'` |
| HeaderTemplate | `null` | `null` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsCalendarOpen | `[Boolean, String]` | `undefined` |
| IsGroupLabelVisible | `[Boolean, String]` | `false` |
| IsOutOfScopeEnabled | `[Boolean, String]` | `true` |
| IsTodayHighlighted | `[Boolean, String]` | `true` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| MaxDate | `[globalThis.Date, String]` | `() => new globalThis.Date(new globalThis.Date().getFullYear() + 100, 11, 31)` |
| MinDate | `[globalThis.Date, String]` | `() => new globalThis.Date(new globalThis.Date().getFullYear() - 100, 0, 1)` |
| PlaceholderText | `String` | `''` |
| Language | `String` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Visibility | `String` | `'Visible'` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| Background | `String` | `'{ThemeResource CalendarDatePickerBackground}'` |
| Foreground | `String` | `'{ThemeResource CalendarDatePickerTextForeground}'` |
| BorderBrush | `String` | `'{ThemeResource CalendarDatePickerBorderBrush}'` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |
| RequestedTheme | `String` | `'Default'` |

声明事件为 `update:Date`、`update:IsCalendarOpen`、`DateChanged`、`Opened`、`Closed`、`CalendarViewDayItemChanging`。

公开成员为 `Date`、`IsCalendarOpen`、`SetDisplayDate`、`SetYearDecadeDisplayDimensions`、`Focus`。

模板事件处理器包括 `focus` → `sound.focus`。

## CalendarView

源码 [src/components/CalendarView.vue](../src/components/CalendarView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| CalendarIdentifier | `String` | `'GregorianCalendar'` |
| DayOfWeekFormat | `String` | `'{dayofweek.abbreviated(2)}'` |
| DisplayMode | `String` | `'Month'` |
| FirstDayOfWeek | `[String, Number]` | `'Sunday'` |
| IsGroupLabelVisible | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsOutOfScopeEnabled | `[Boolean, String]` | `true` |
| IsTodayHighlighted | `[Boolean, String]` | `true` |
| MaxDate | `[Date, String, Number]` | `undefined` |
| MinDate | `[Date, String, Number]` | `undefined` |
| NumberOfWeeksInView | `[Number, String]` | `6` |
| SelectedDates | `[Array, String]` | `undefined` |
| SelectionMode | `String` | `'Single'` |
| Language | `String` | `''` |
| RequestedTheme | `String` | `'Default'` |
| SelectedDatesChanged | `[String, Function]` | `undefined` |
| CalendarViewDayItemChanging | `[String, Function]` | `undefined` |
| Style | `[Object, String]` | 未显式声明 |
| Width | `[Number, String]` | 未显式声明 |
| Height | `[Number, String]` | 未显式声明 |
| MinWidth | `[Number, String]` | 未显式声明 |
| MinHeight | `[Number, String]` | 未显式声明 |
| MaxWidth | `[Number, String]` | 未显式声明 |
| MaxHeight | `[Number, String]` | 未显式声明 |
| Margin | `[Number, String]` | 未显式声明 |
| Padding | `[Number, String]` | 未显式声明 |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| CornerRadius | `[Number, String]` | 未显式声明 |
| BorderThickness | `[Number, String]` | 未显式声明 |
| CalendarItemBorderThickness | `[Number, String]` | 未显式声明 |
| CalendarItemCornerRadius | `[Number, String]` | 未显式声明 |
| DayItemFontFamily | `String` | 未显式声明 |
| DayItemFontSize | `[Number, String]` | 未显式声明 |
| DayItemFontWeight | `[Number, String]` | 未显式声明 |
| DayItemMargin | `[Number, String]` | 未显式声明 |
| FirstOfMonthLabelFontFamily | `String` | 未显式声明 |
| FirstOfMonthLabelFontSize | `[Number, String]` | 未显式声明 |
| FirstOfMonthLabelFontWeight | `[Number, String]` | 未显式声明 |
| FirstOfMonthLabelMargin | `[Number, String]` | 未显式声明 |
| MonthYearItemFontFamily | `String` | 未显式声明 |
| MonthYearItemFontSize | `[Number, String]` | 未显式声明 |
| MonthYearItemFontWeight | `[Number, String]` | 未显式声明 |
| MonthYearItemMargin | `[Number, String]` | 未显式声明 |
| FirstOfYearDecadeLabelFontFamily | `String` | 未显式声明 |
| FirstOfYearDecadeLabelFontSize | `[Number, String]` | 未显式声明 |
| FirstOfYearDecadeLabelFontWeight | `[Number, String]` | 未显式声明 |
| FirstOfYearDecadeLabelMargin | `[Number, String]` | 未显式声明 |
| TodayFontWeight | `[Number, String]` | 未显式声明 |
| Foreground | `String` | 未显式声明 |
| Background | `String` | 未显式声明 |
| BorderBrush | `String` | 未显式声明 |
| BlackoutStrikethroughBrush | `String` | 未显式声明 |
| SelectedHoverBorderBrush | `String` | 未显式声明 |
| SelectedPressedBorderBrush | `String` | 未显式声明 |
| SelectedDisabledBorderBrush | `String` | 未显式声明 |
| SelectedBorderBrush | `String` | 未显式声明 |
| HoverBorderBrush | `String` | 未显式声明 |
| PressedBorderBrush | `String` | 未显式声明 |
| CalendarItemBorderBrush | `String` | 未显式声明 |
| TodaySelectedInnerBorderBrush | `String` | 未显式声明 |
| TodayForeground | `String` | 未显式声明 |
| DisabledForeground | `String` | 未显式声明 |
| BlackoutForeground | `String` | 未显式声明 |
| SelectedForeground | `String` | 未显式声明 |
| SelectedHoverForeground | `String` | 未显式声明 |
| SelectedPressedForeground | `String` | 未显式声明 |
| SelectedDisabledForeground | `String` | 未显式声明 |
| PressedForeground | `String` | 未显式声明 |
| OutOfScopeForeground | `String` | 未显式声明 |
| OutOfScopeHoverForeground | `String` | 未显式声明 |
| OutOfScopePressedForeground | `String` | 未显式声明 |
| CalendarItemForeground | `String` | 未显式声明 |
| TodayBackground | `String` | 未显式声明 |
| TodayBlackoutBackground | `String` | 未显式声明 |
| TodayBlackoutForeground | `String` | 未显式声明 |
| TodayHoverBackground | `String` | 未显式声明 |
| TodayPressedBackground | `String` | 未显式声明 |
| TodayDisabledBackground | `String` | 未显式声明 |
| BlackoutBackground | `String` | 未显式声明 |
| OutOfScopeBackground | `String` | 未显式声明 |
| CalendarItemBackground | `String` | 未显式声明 |
| CalendarItemHoverBackground | `String` | 未显式声明 |
| CalendarItemPressedBackground | `String` | 未显式声明 |
| CalendarItemDisabledBackground | `String` | 未显式声明 |

声明事件为 `SelectedDatesChanged`、`CalendarViewDayItemChanging`、`update:SelectedDates`、`update:DisplayMode`。

公开成员为 `SelectedDates`、`SelectionMode`、`Language`、`CalendarIdentifier`、`DisplayMode`、`SetDisplayDate`、`SetYearDecadeDisplayDimensions`、`Focus`、`FocusFirst`、`FocusDate`。

模板事件处理器包括 `focus` → `soundFocus`。

## Canvas

源码 [src/components/Canvas.vue](../src/components/Canvas.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| IsHitTestVisible | `[String, Boolean]` | `true` |
| Opacity | `[String, Number]` | `1` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## CaptureElement

源码 [src/components/CaptureElement.vue](../src/components/CaptureElement.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Source | `[String, Object]` | `null` |
| Stretch | `String` | `'Uniform'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `PreviewFailed`。

公开成员为 `Source`。

## Case

源码 [src/components/Case.vue](../src/components/Case.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `[String, Number, Object, Array]` | `null` |
| Value | `[String, Number, Boolean, Object]` | `null` |
| IsDefault | `Boolean` | `false` |

声明事件为 无静态声明。

公开成员为 `Content`、`IsDefault`、`Value`。

## Chart

源码 [src/components/Chart.vue](../src/components/Chart.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Data | `ChartData` | 未显式声明 |
| Axes | `ChartAxes` | 未显式声明 |
| Series | `readonly ChartSeries[]` | 未显式声明 |
| Height | `number \| string` | `320` |
| ShowLegend | `boolean \| string` | `false` |
| LegendTitle | `string` | 未显式声明 |
| Locale | `string` | 未显式声明 |
| AccessibleName | `string` | 未显式声明 |
| AccessibleDescription | `string` | 未显式声明 |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## CheckBox

源码 [src/components/CheckBox.vue](../src/components/CheckBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `[String, Number]` | `''` |
| IsChecked | `[Boolean, String, null]` | `undefined` |
| IsThreeState | `[Boolean, String]` | `undefined` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| Margin | `String` | `''` |

声明事件为 `Click`、`update:IsChecked`、`Checked`、`Unchecked`、`Indeterminate`。

公开成员为 `IsChecked`、`IsEnabled`、`Content`、`Element`。

模板事件处理器包括 `focus` → `sound.focus`、`click` → `toggle`、`pointerenter` → `iconInput.PointerEntered`、`pointerleave` → `iconInput.PointerExited`、`pointerdown` → `iconInput.PointerPressed`、`pointerup` → `iconInput.PointerReleased`、`pointercancel` → `iconInput.PointerExited`、`lostpointercapture` → `iconInput.PointerExited`、`keydown` → `onKeyDown`、`keyup` → `onKeyUp`、`focusout` → `onLostFocus`。

## ColorPicker

源码 [src/components/ColorPicker.vue](../src/components/ColorPicker.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Color | `[String, Object]` | `undefined` |
| ColorSpectrumShape | `[String, Number]` | `undefined` |
| IsMoreButtonVisible | `[Boolean, String]` | `false` |
| IsColorPreviewVisible | `[Boolean, String]` | `undefined` |
| IsColorSliderVisible | `[Boolean, String]` | `undefined` |
| IsColorChannelTextInputVisible | `[Boolean, String]` | `undefined` |
| IsHexInputVisible | `[Boolean, String]` | `undefined` |
| IsAlphaEnabled | `[Boolean, String]` | `undefined` |
| IsAlphaSliderVisible | `[Boolean, String]` | `undefined` |
| IsAlphaTextInputVisible | `[Boolean, String]` | `undefined` |
| modelValue | `String` | `'#0067C0'` |
| isColorPreviewVisible | `Boolean` | `true` |
| isColorSliderVisible | `Boolean` | `true` |
| isColorChannelTextInputVisible | `Boolean` | `true` |
| isHexInputVisible | `Boolean` | `true` |
| isAlphaEnabled | `Boolean` | `false` |
| isAlphaSliderVisible | `Boolean` | `true` |
| previousColor | `String` | `null` |
| colorSpectrumShape | `String` | `'Box'` |

声明事件为 `update:modelValue`、`update:Color`、`ColorChanged`。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `focus` → `soundFocus`、`pointerdown` → `onSpectrumDown`、`pointermove` → `onSpectrumMove`、`pointerup` → `onSpectrumUp`、`pointercancel` → `onSpectrumCancel`、`lostpointercapture` → `onSpectrumCancel`、`focus` → `onSpectrumFocus`、`blur` → `onSpectrumBlur`、`pointerdown` → `onValueDown`、`pointerdown` → `onAlphaDown`、`update:Text` → `onHexTextChanged`、`update:Value` → `onRgbValueInput('r', $event)`、`update:Value` → `onRgbValueInput('g', $event)`、`update:Value` → `onRgbValueInput('b', $event)`、`update:Value` → `onHsvValueInput('h', $event)`、`update:Value` → `onHsvValueInput('s', $event)`、`update:Value` → `onHsvValueInput('v', $event)`、`update:Value` → `onOpacityInput`。

## ColumnDefinition

源码 [src/components/ColumnDefinition.vue](../src/components/ColumnDefinition.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Width | `[String, Number]` | `'*'` |
| MinWidth | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## ComboBox

源码 [src/components/ComboBox.vue](../src/components/ComboBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[Array, String]` | `undefined` |
| ItemTemplate | `[String, Object, Function]` | `undefined` |
| Header | `null` | `''` |
| HeaderTemplate | `null` | `undefined` |
| Description | `null` | `''` |
| ItemContainerStyle | `null` | `undefined` |
| PlaceholderText | `[String, Number]` | `''` |
| IsEditable | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsDropDownOpen | `[Boolean, String]` | `undefined` |
| SelectedIndex | `[Number, String]` | `undefined` |
| SelectedItem | `null` | `undefined` |
| SelectedValue | `null` | `undefined` |
| SelectedValuePath | `[String, Number]` | `''` |
| DisplayMemberPath | `[String, Number]` | `''` |
| Text | `[String, Number]` | `undefined` |
| IsTextSearchEnabled | `[Boolean, String]` | `true` |
| SelectionChangedTrigger | `String` | `'Committed'` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| IsTabStop | `[Boolean, String]` | `true` |
| RequestedTheme | `String` | `'Default'` |
| Visibility | `String` | `'Visible'` |
| Background | `[String, Object]` | `''` |
| Foreground | `String` | `''` |
| BorderBrush | `[String, Object]` | `''` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `4` |
| Padding | `[String, Number]` | `''` |
| PlaceholderForeground | `String` | `''` |
| FontFamily | `String` | `''` |
| FontSize | `[String, Number]` | `''` |
| FontWeight | `[String, Number]` | `''` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Top'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Top'` |
| MaxDropDownHeight | `[Number, String]` | `504` |

声明事件为 `DropDownOpened`、`DropDownClosed`、`SelectionChanged`、`TextSubmitted`、`Loaded`。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `keydown` → `onInputKeyDown`、`pointerdown` → `onPointerDown`、`pointerenter` → `AnimatedGlyphInput.PointerEntered`、`pointerleave` → `AnimatedGlyphInput.PointerExited`、`pointerdown` → `AnimatedGlyphInput.PointerPressed`、`pointerup` → `AnimatedGlyphInput.PointerReleased`、`pointercancel` → `AnimatedGlyphInput.PointerExited`、`lostpointercapture` → `AnimatedGlyphInput.PointerReleased`、`keydown` → `AnimatedGlyphInput.KeyDown`、`keyup` → `AnimatedGlyphInput.KeyUp`、`focusin` → `sound.focus`、`focusout` → `AnimatedGlyphInput.LostFocus`、`click` → `beginEditing`、`keydown` → `onEditableDisplayKeyDown`、`click` → `toggleEditableDropDown`、`pointerdown` → ``、`click` → `toggle`、`keydown` → `onButtonKeyDown`、`wheel` → `onPointerWheelChanged`、`contextmenu` → `close`、`pointerdown` → `close`、`keydown` → `onFlyoutKeyDown`、`pointerdown` → `onFlyoutPointerDown`、`pointerleave` → `onFlyoutPointerLeave`、`pointermove` → `onFlyoutPointerMove`、`click` → `onFlyoutClick`、`click` → `select(index)`。

## CommandBar

源码 [src/components/CommandBar.vue](../src/components/CommandBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | 未显式声明 | `undefined` |
| PrimaryCommands | 未显式声明 | `undefined` |
| SecondaryCommands | 未显式声明 | `undefined` |
| IsOpen | `[Boolean, String]` | `false` |
| IsSticky | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsDynamicOverflowEnabled | `[Boolean, String]` | `true` |
| DefaultLabelPosition | `String` | `'Bottom'` |
| ClosedDisplayMode | `String` | `'Compact'` |
| OverflowButtonVisibility | `String` | `'Auto'` |
| Background | 未显式声明 | `undefined` |
| Foreground | 未显式声明 | `undefined` |
| Padding | 未显式声明 | `'4,0,0,0'` |
| CornerRadius | 未显式声明 | `undefined` |
| HorizontalAlignment | `String` | `'Stretch'` |

声明事件为 `Opening`、`Opened`、`Closing`、`Closed`、`DynamicOverflowItemsChanging`、`update:IsOpen`、`update:IsSticky`、`update:IsEnabled`、`update:IsDynamicOverflowEnabled`、`update:DefaultLabelPosition`、`update:ClosedDisplayMode`、`update:OverflowButtonVisibility`、`update:PrimaryCommands`、`update:SecondaryCommands`、`update:Content`、`update:Background`、`update:Foreground`、`update:Padding`、`update:CornerRadius`、`update:HorizontalAlignment`。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `keydown` → `onKeyDown`、`focus` → `sound.focus`、`click` → `setOpen(!isOpen)`、`pointerdown` → `setOpen(false)`、`keydown` → `onOverflowKeyDown`。

## CommandBarFlyout

源码 [src/components/CommandBarFlyout.vue](../src/components/CommandBarFlyout.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| PrimaryCommands | 未显式声明 | `undefined` |
| SecondaryCommands | 未显式声明 | `undefined` |
| AlwaysExpanded | `[Boolean, String]` | `false` |
| Placement | `String` | `'Top'` |
| ShowMode | `String` | `'Standard'` |
| AreOpenCloseAnimationsEnabled | `[Boolean, String]` | `true` |
| ShouldConstrainToRootBounds | `[Boolean, String]` | `true` |
| LightDismissOverlayMode | `String` | `'Auto'` |

声明事件为 `Opening`、`Opened`、`Closing`、`Closed`、`update:PrimaryCommands`、`update:SecondaryCommands`、`update:AlwaysExpanded`、`update:Placement`、`update:ShowMode`、`update:AreOpenCloseAnimationsEnabled`、`update:ShouldConstrainToRootBounds`、`update:LightDismissOverlayMode`。

公开成员为 `ShowAt`、`Hide`。

模板事件处理器包括 `keydown` → `onKeyDown`、`pointerdown` → ``、`click` → `setExpanded(!expanded)`。

## ContentDialog

源码 [src/components/ContentDialog.vue](../src/components/ContentDialog.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Title | `[String, Number, Object]` | `''` |
| Content | `[String, Number, Object]` | `''` |
| TitleTemplate | `[String, Object, Function]` | `undefined` |
| ContentTemplate | `[String, Object, Function]` | `undefined` |
| PrimaryButtonText | `[String, Number]` | `''` |
| SecondaryButtonText | `[String, Number]` | `''` |
| CloseButtonText | `[String, Number]` | `''` |
| PrimaryButtonStyle | `[String, Object]` | `'{ThemeResource DefaultButtonStyle}'` |
| SecondaryButtonStyle | `[String, Object]` | `'{ThemeResource DefaultButtonStyle}'` |
| CloseButtonStyle | `[String, Object]` | `'{ThemeResource DefaultButtonStyle}'` |
| PrimaryButtonCommand | `[Object, Function, String]` | `undefined` |
| SecondaryButtonCommand | `[Object, Function, String]` | `undefined` |
| CloseButtonCommand | `[Object, Function, String]` | `undefined` |
| PrimaryButtonCommandParameter | `null` | `undefined` |
| SecondaryButtonCommandParameter | `null` | `undefined` |
| CloseButtonCommandParameter | `null` | `undefined` |
| DefaultButton | `String` | `'None'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsPrimaryButtonEnabled | `[Boolean, String]` | `true` |
| IsSecondaryButtonEnabled | `[Boolean, String]` | `true` |
| FullSizeDesired | `[Boolean, String]` | `false` |
| RequestedTheme | `String` | `'Default'` |
| XamlRoot | `[Object, String]` | `undefined` |
| Style | `[String, Object]` | `'{StaticResource DefaultContentDialogStyle}'` |
| Foreground | `String` | `'{ThemeResource ContentDialogForeground}'` |
| Background | `String` | `'{ThemeResource ContentDialogBackground}'` |
| BorderBrush | `String` | `'{ThemeResource ContentDialogBorderBrush}'` |
| BorderThickness | `[String, Number]` | `'{ThemeResource ContentDialogBorderWidth}'` |
| CornerRadius | `[String, Number]` | `'{ThemeResource OverlayCornerRadius}'` |
| FlowDirection | `String` | `'LeftToRight'` |

声明事件为 `PrimaryButtonClick`、`SecondaryButtonClick`、`CloseButtonClick`、`Opened`、`Closing`、`Closed`、`Loaded`。

公开成员为 `ShowAsync`、`Hide`。

模板事件处理器包括 `after-leave` → `finishClose`、`keydown` → `onKeyDown`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## ContentPresenter

源码 [src/components/ContentPresenter.vue](../src/components/ContentPresenter.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null as unknown as PropType<unknown>` | `'' as unknown` |
| ContentTemplate | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| ContentTransitions | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Foreground | `[String, Object]` | `''` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Stretch'` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## CopyFeedbackIcon

源码 [src/components/CopyFeedbackIcon.vue](../src/components/CopyFeedbackIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| sequence | `number` | `0` |
| size | `number` | `16` |

声明事件为 无静态声明。

公开成员为 `Play`、`Stop`。

## DatePicker

源码 [src/components/DatePicker.vue](../src/components/DatePicker.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| CalendarIdentifier | `String` | `'GregorianCalendar'` |
| Date | `[globalThis.Date, String]` | `undefined` |
| SelectedDate | `[globalThis.Date, String]` | `undefined` |
| DayFormat | `String` | `'day.integer'` |
| DayVisible | `[Boolean, String]` | `true` |
| MonthFormat | `String` | `'month.full'` |
| MonthVisible | `[Boolean, String]` | `true` |
| YearFormat | `String` | `'year.full'` |
| YearVisible | `[Boolean, String]` | `true` |
| MinYear | `[globalThis.Date, String]` | `() => new globalThis.Date(new globalThis.Date().getFullYear() - 100, 0, 1)` |
| MaxYear | `[globalThis.Date, String]` | `() => new globalThis.Date(new globalThis.Date().getFullYear() + 100, 11, 31)` |
| Header | `null` | `null` |
| HeaderTemplate | `null` | `null` |
| Orientation | `String` | `'Horizontal'` |
| IsEnabled | `[Boolean, String]` | `true` |
| Language | `String` | `''` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| RequestedTheme | `String` | `'Default'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| Visibility | `String` | `'Visible'` |
| FontSize | `[String, Number]` | `''` |
| FontFamily | `String` | `''` |
| FontWeight | `[String, Number]` | `'Normal'` |
| Background | `String` | `'{ThemeResource DatePickerButtonBackground}'` |
| Foreground | `String` | `'{ThemeResource DatePickerButtonForeground}'` |
| BorderBrush | `String` | `'{ThemeResource DatePickerButtonBorderBrush}'` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |

声明事件为 `DateChanged`、`SelectedDateChanged`、`update:Date`、`update:SelectedDate`。

公开成员为 `Date`、`SelectedDate`、`Focus`。

## DateTimePickerFlyout

源码 [src/components/DateTimePickerFlyout.vue](../src/components/DateTimePickerFlyout.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Kind | `String` | `'DatePicker'` |
| Columns | `[Array, String]` | `() => []` |
| RequestedTheme | `String` | `'Default'` |
| LightDismissOverlayMode | `String` | `'Auto'` |

声明事件为 `Closed`、`SelectionChanged`。

公开成员为 `ShowAt`、`Hide`、`Flush`、`IsOpen`。

模板事件处理器包括 `pointerdown` → `OnLightDismiss`、`keydown` → `OnKeyDown`。

## DesignResourceTable

源码 [src/components/DesignResourceTable.vue](../src/components/DesignResourceTable.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Kind | `'Typography' \| 'Spacing'` | 未显式声明 |
| Text | `(key: string) => string` | 未显式声明 |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `Click` → `copy(key)`。

## DropDownButton

源码 [src/components/DropDownButton.vue](../src/components/DropDownButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `undefined` |
| ContentTemplate | `null` | `undefined` |
| ContentTransitions | `null` | `undefined` |
| Flyout | `null` | `null` |
| Command | `[Object, String]` | `undefined` |
| CommandParameter | 未显式声明 | `undefined` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| ClickMode | `String` | `'Release'` |
| RequestedTheme | `String` | `'Default'` |
| Visibility | `String` | `'Visible'` |
| Background | `[String, Object]` | `''` |
| Foreground | `String` | `''` |
| BorderBrush | `String` | `''` |
| BackgroundSizing | `String` | `'InnerBorderEdge'` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `4` |
| Padding | `[String, Number]` | `'11,5,11,6'` |
| Margin | `[String, Number]` | `0` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| HorizontalContentAlignment | `String` | `'Center'` |
| VerticalContentAlignment | `String` | `'Center'` |
| FontFamily | `String` | `'{ThemeResource ContentControlThemeFontFamily}'` |
| FontSize | `[String, Number]` | `14` |
| FontWeight | `String` | `'Normal'` |
| UseSystemFocusVisuals | `[Boolean, String]` | `true` |
| FocusVisualMargin | `[String, Number]` | `-3` |

声明事件为 `Click`、`GotFocus`、`LostFocus`、`KeyDown`、`KeyUp`、`ContextRequested`、`PointerEntered`、`PointerExited`、`PointerMoved`、`PointerPressed`、`PointerReleased`、`PointerCanceled`、`PointerCaptureLost`。

公开成员为 `Element`、`Name`、`Content`、`ContentTemplate`、`ContentTransitions`、`IsEnabled`、`RequestedTheme`、`Command`、`CommandParameter`、`Flyout`、`IsPressed`、`IsPointerOver`、`Focus`。

模板事件处理器包括 `Click` → `onButtonClick`、`GotFocus` → `forwardButtonEvent('GotFocus')`、`LostFocus` → `forwardButtonEvent('LostFocus')`、`KeyDown` → `forwardButtonEvent('KeyDown')`、`KeyUp` → `forwardButtonEvent('KeyUp')`、`PointerEntered` → `forwardButtonEvent('PointerEntered')`、`PointerExited` → `forwardButtonEvent('PointerExited')`、`PointerMoved` → `forwardButtonEvent('PointerMoved')`、`PointerPressed` → `forwardButtonEvent('PointerPressed')`、`PointerReleased` → `forwardButtonEvent('PointerReleased')`、`PointerCanceled` → `forwardButtonEvent('PointerCanceled')`、`PointerCaptureLost` → `forwardButtonEvent('PointerCaptureLost')`、`ContextRequested` → `contextRequestedListener`。

## Ellipse

源码 [src/components/Ellipse.vue](../src/components/Ellipse.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Fill | `[String, Object]` | `''` |
| Stroke | `[String, Object]` | `''` |
| StrokeThickness | `[String, Number]` | `''` |
| StrokeDashArray | `[String, Array]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Opacity | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |
| Visibility | `String` | `'Visible'` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## Expander

源码 [src/components/Expander.vue](../src/components/Expander.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Header | `[String, Number]` | `''` |
| Content | `[String, Number]` | `''` |
| Description | `[String, Number]` | `''` |
| HeaderIcon | `String` | `''` |
| IsExpanded | `[Boolean, String]` | `false` |
| ExpandDirection | `[String, Number]` | `'Down'` |
| Padding | `[String, Number]` | `'16'` |
| Background | `[String, Object]` | `'{ThemeResource ExpanderContentBackground}'` |
| BorderBrush | `[String, Object]` | `'{ThemeResource ExpanderContentBorderBrush}'` |
| BorderThickness | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |
| IsEnabled | `[Boolean, String]` | `true` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Stretch'` |
| Width | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |

声明事件为 `update:IsExpanded`、`Expanding`、`Collapsed`。

公开成员为 `IsExpanded`。

模板事件处理器包括 `update:IsExpanded` → `$emit('update:IsExpanded', $event)`、`Expanding` → `forwardExpanding`、`Collapsed` → `forwardCollapsed`。

## ExpanderBase

源码 [src/components/ExpanderBase.vue](../src/components/ExpanderBase.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Header | `[String, Number]` | `''` |
| Content | `[String, Number]` | `''` |
| Description | `[String, Number]` | `''` |
| HeaderIcon | `String` | `''` |
| HeaderTemplate | `[Object, Function, String]` | `null` |
| HeaderTemplateSelector | `[Object, Function, String]` | `null` |
| IsExpanded | `[Boolean, String]` | `false` |
| ExpandDirection | `[String, Number]` | `'Down'` |
| Padding | `[String, Number]` | `'16'` |
| Background | `[String, Object]` | `'{ThemeResource ExpanderContentBackground}'` |
| BorderBrush | `[String, Object]` | `'{ThemeResource ExpanderContentBorderBrush}'` |
| BorderThickness | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |
| IsEnabled | `[Boolean, String]` | `true` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Stretch'` |
| Width | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |

声明事件为 `update:IsExpanded`、`Expanding`、`Collapsed`。

公开成员为 `IsExpanded`。

模板事件处理器包括 `focus` → `sound.focus`、`click` → `onHeaderClick`、`keydown` → `onHeaderKeyDown`、`pointerenter` → `AnimatedGlyphInput.PointerEntered`、`pointerleave` → `AnimatedGlyphInput.PointerExited`、`pointerdown` → `AnimatedGlyphInput.PointerPressed`、`pointerup` → `AnimatedGlyphInput.PointerReleased`、`pointercancel` → `AnimatedGlyphInput.PointerExited`、`lostpointercapture` → `AnimatedGlyphInput.PointerReleased`、`keyup` → `AnimatedGlyphInput.KeyUp`、`blur` → `AnimatedGlyphInput.LostFocus`。

## FlipView

源码 [src/components/FlipView.vue](../src/components/FlipView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[String, Array, Object]` | `null` |
| SelectedIndex | `[Number, String]` | `undefined` |
| SelectedItem | `[Object, String, Number, Boolean]` | `undefined` |
| Orientation | `String` | `undefined` |
| FlowDirection | `String` | `undefined` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Stretch'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| ItemTemplate | `[String, Object]` | `undefined` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| BorderBrush | `[String, Object]` | `''` |
| BorderThickness | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `''` |

声明事件为 `SelectionChanged`、`update:SelectedIndex`、`update:SelectedItem`。

公开成员为 `SelectedIndex`、`SelectedItem`、`MovePrevious`、`MoveNext`。

模板事件处理器包括 `pointerenter` → `onMouseEnter($event)`、`pointerleave` → `onMouseLeave`、`focusin` → `onFocusIn`、`focusout` → `onFocusOut`、`keydown` → `onKeyDown`、`wheel` → `onWheel`、`pointerdown` → `onPointerDown`、`pointermove` → `onPointerMove`、`pointerup` → `onPointerUp`、`pointercancel` → `onPointerCancel`、`lostpointercapture` → `onLostPointerCapture`、`touchstart` → `onTouchStart`、`touchmove` → `onTouchMove`、`touchend` → `onTouchEnd`、`touchcancel` → `onTouchCancel`、`focusin` → `onItemFocus(index)`、`pointerenter` → `onNavigationButtonEnter($event, 'previous')`、`pointerdown` → `onNavigationButtonPressed('previous')`、`pointerup` → `onNavigationButtonReleased($event, 'previous')`、`pointercancel` → `onNavigationButtonCanceled('previous')`、`pointerleave` → `previousButtonState = ''; onButtonLeave()`、`click` → `prev`、`pointerenter` → `onNavigationButtonEnter($event, 'next')`、`pointerdown` → `onNavigationButtonPressed('next')`、`pointerup` → `onNavigationButtonReleased($event, 'next')`、`pointercancel` → `onNavigationButtonCanceled('next')`、`pointerleave` → `nextButtonState = ''; onButtonLeave()`、`click` → `next`。

## Flyout

源码 [src/components/Flyout.vue](../src/components/Flyout.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Placement | `String` | `'Top'` |
| ShowMode | `String` | `'Standard'` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| AreOpenCloseAnimationsEnabled | `[Boolean, String]` | `true` |
| ShouldConstrainToRootBounds | `[Boolean, String]` | `true` |
| AllowFocusOnInteraction | `[Boolean, String]` | `true` |
| AllowFocusWhenDisabled | `[Boolean, String]` | `false` |
| FlyoutPresenterStyle | `null as unknown as PropType<unknown>` | `undefined as unknown` |

声明事件为 `Opening`、`Opened`、`Closing`、`Closed`、`update:Content`、`update:Placement`、`update:ShowMode`、`update:LightDismissOverlayMode`、`update:AreOpenCloseAnimationsEnabled`、`update:ShouldConstrainToRootBounds`、`update:AllowFocusOnInteraction`、`update:AllowFocusWhenDisabled`、`update:FlyoutPresenterStyle`。

公开成员为 `Content`、`ShowAt`、`Hide`、`IsOpen`、`Target`、`IsConstrainedToRootBounds`。

模板事件处理器包括 `pointerdown` → `onLightDismiss`、`pointerdown` → ``。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## FlyoutAnimation

源码 [src/components/FlyoutAnimation.vue](../src/components/FlyoutAnimation.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Open | `Boolean` | `undefined` |
| Autoplay | `Boolean` | `true` |
| Origin | `String as PropType<FlyoutAnimationOrigin>` | `'edge'` |
| Direction | `String as PropType<FlyoutAnimationDirection>` | `'top'` |
| OriginElement | `[String, Object, Function] as PropType<Resolvable<FlyoutAnimationOriginElement>>` | `null` |
| StartRect | `[Object, Function] as PropType<       Resolvable<FlyoutAnimationRect \| null> \| ((targetRect: DOMRect) => FlyoutAnimationRect \| null)     >` | `null` |
| Duration | `Number` | `750` |
| Easing | `String` | `'cubic-bezier(0.102, 0.700, 0.000, 1.007)'` |
| Margin | `Number` | `15` |
| StripSize | `Number` | `36` |
| RespectReducedMotion | `Boolean` | `true` |

声明事件为 无静态声明。

公开成员为 `play`、`cancel`、`isPlaying`。

## FocusVisual

源码 [src/components/FocusVisual.vue](../src/components/FocusVisual.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Margin | `string \| number` | `-3` |
| CornerRadius | `string \| number` | `4` |
| TargetBorderThickness | `string \| number` | `1` |
| PrimaryThickness | `string \| number` | `2` |
| SecondaryThickness | `string \| number` | `1` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## FontIcon

源码 [src/components/FontIcon.vue](../src/components/FontIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Glyph | `[String, Number]` | `''` |
| FontFamily | `String` | `'WinUIOnWeb Fluent Icons'` |
| FontSize | `[String, Number]` | `20` |
| FontStyle | `String` | `'Normal'` |
| FontWeight | `[String, Number]` | `'Normal'` |
| IsTextScaleFactorEnabled | `[Boolean, String]` | `true` |
| MirroredWhenRightToLeft | `[Boolean, String]` | `false` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## Frame

源码 [src/components/Frame.vue](../src/components/Frame.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `[String, Number, Object]` | `null` |
| ContentTransitions | `[String, Object, Array]` | `null` |
| IsNavigationStackEnabled | `[Boolean, String]` | `true` |
| Background | `[String, Object]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `update:Content`、`Navigating`、`Navigated`、`NavigationFailed`、`NavigationStopped`。

公开成员为 `Content`、`CanGoBack`、`CanGoForward`、`BackStack`、`ForwardStack`、`BackStackDepth`、`CurrentSourcePageType`、`IsNavigationStackEnabled`、`Navigate`、`NavigateToType`、`GoBack`、`GoForward`。

## Grid

源码 [src/components/Grid.vue](../src/components/Grid.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| BackgroundSizing | `String` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `0` |
| CornerRadius | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| ColumnDefinitions | `[String, Array, Object]` | `''` |
| RowDefinitions | `[String, Array, Object]` | `''` |
| ColumnSpacing | `[String, Number]` | `0` |
| RowSpacing | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |
| Visibility | `String` | `'Visible'` |
| Shadow | `[String, Object]` | `null` |
| Translation | `[String, Object]` | `() => ({ X: 0, Y: 0, Z: 0 })` |

声明事件为 `update:Shadow`、`update:Translation`。

公开成员为 `Element`、`Shadow`、`Translation`。

模板事件处理器包括 `contextmenu` → `onContextMenu`。

## GridColumnDefinitions

源码 [src/components/GridColumnDefinitions.vue](../src/components/GridColumnDefinitions.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## GridDefinitions

源码 [src/components/GridDefinitions.vue](../src/components/GridDefinitions.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| axis | `'columns' \| 'rows'` | 未显式声明 |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## GridRowDefinitions

源码 [src/components/GridRowDefinitions.vue](../src/components/GridRowDefinitions.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## GridView

源码 [src/components/GridView.vue](../src/components/GridView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[String, Array, Object]` | `null` |
| IsGrouped | `[Boolean, String]` | `undefined` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsItemClickEnabled | `[Boolean, String]` | `undefined` |
| CanDragItems | `[Boolean, String]` | `undefined` |
| CanReorderItems | `[Boolean, String]` | `undefined` |
| AllowDrop | `[Boolean, String]` | `undefined` |
| FlowDirection | `String` | `'LeftToRight'` |
| SelectionMode | `String` | `undefined` |
| SelectedItems | `[String, Array]` | `undefined` |
| SelectedItem | `null` | `undefined` |
| SelectedIndex | `[Number, String]` | `undefined` |
| ItemTemplate | `[String, Object]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `''` |
| ScrollViewer.IsHorizontalScrollChainingEnabled | `[Boolean, String]` | `true` |

声明事件为 `ItemClick`、`SelectionChanged`、`DragItemsStarting`、`DragItemsCompleted`、`DragOver`、`Drop`、`update:SelectedItems`、`update:SelectedItem`、`update:SelectedIndex`、`update:ItemsSource`。

公开成员为 `ScrollIntoGroup`。

模板事件处理器包括 `focus` → `soundFocus`、`dragover` → `onContainerDragOver`、`dragenter` → `onContainerDragEnter`、`drop` → `onContainerDrop`、`dragleave` → `onContainerDragLeave`、`keydown` → `onGroupHeaderClick($event, group)`、`click` → `onGroupHeaderClick($event, group)`、`click` → `onItemClick($event, item, getFlatIndex(item, group, itemIndex))`、`keydown` → `onItemKeyDown($event, item, getFlatIndex(item, group, itemIndex))`、`focus` → `onItemFocus(getFlatIndex(item, group, itemIndex))`、`click` → `entry.type === 'item' ? onItemClick($event, entry.item, entry.index) : null`、`keydown` → `entry.type === 'item' ? onItemKeyDown($event, entry.item, entry.index) : null`、`focus` → `entry.type === 'item' ? onItemFocus(entry.index) : null`、`dragstart` → `entry.type === 'item' ? onDragStart($event, entry.index) : null`、`dragenter` → `entry.type === 'item' ? onItemDragEnter($event, entry.index) : null`、`dragover` → `entry.type === 'item' ? onItemDragOver($event, entry.index) : null`、`pointerdown` → `entry.type === 'item' ? onItemPointerDown($event, entry.index) : null`、`pointermove` → `entry.type === 'item' ? onItemPointerMove($event, entry.index) : null`、`pointerup` → `entry.type === 'item' ? onItemPointerUp($event) : null`、`pointercancel` → `entry.type === 'item' ? onItemPointerCancel($event) : null`、`lostpointercapture` → `entry.type === 'item' ? onItemLostPointerCapture($event) : null`、`dragend` → `entry.type === 'item' ? onDragEnd($event) : null`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## HyperlinkButton

源码 [src/components/HyperlinkButton.vue](../src/components/HyperlinkButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `''` |
| NavigateUri | `String` | `''` |
| TargetName | `String` | `''` |
| ContentTemplate | `null` | `undefined` |
| ContentTransitions | `null` | `undefined` |
| RequestedTheme | `String` | `'Default'` |
| Command | `[Object, String]` | `undefined` |
| CommandParameter | `null` | `undefined` |
| ClickMode | `String` | `'Release'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |
| Background | `String` | `''` |
| BackgroundSizing | `String` | `'OuterBorderEdge'` |
| Foreground | `String` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `1` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `'11,5,11,6'` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| HorizontalContentAlignment | `String` | `'Left'` |
| VerticalContentAlignment | `String` | `'Top'` |
| FontFamily | `String` | `''` |
| FontSize | `[String, Number]` | `14` |
| FontWeight | `String` | `'Normal'` |
| CornerRadius | `[String, Number]` | `4` |
| UseSystemFocusVisuals | `[Boolean, String]` | `true` |
| FocusVisualMargin | `[String, Number]` | `-3` |

声明事件为 `Click`。

公开成员为 `IsEnabled`、`NavigateUri`、`Content`、`ContentTemplate`、`ContentTransitions`、`RequestedTheme`、`Command`、`CommandParameter`、`Name`、`Element`、`IsPressed`、`Focus`。

模板事件处理器包括 `focus` → `sound.focus`、`click` → `onClick`、`pointerdown` → `onPointerDown`、`pointerenter` → `onPointerEntered`、`pointermove` → `onPointerMoved`、`pointerup` → `onPointerReleased`、`pointercancel` → `onPointerCanceled`、`lostpointercapture` → `clearPressed`、`pointerleave` → `onPointerExited`、`keydown` → `onKeyDown`、`keyup` → `onKeyUp`、`blur` → `clearPressed`。

## IconSourceElement

源码 [src/components/IconSourceElement.vue](../src/components/IconSourceElement.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IconSource | `[String, Object]` | `null` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## Image

源码 [src/components/Image.vue](../src/components/Image.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Source | `[String, Object] as PropType<unknown>` | `'' as unknown` |
| Stretch | `String` | `'Uniform'` |
| NineGrid | `[String, Number, Object]` | `'0'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Margin | `[String, Number]` | `0` |
| Opacity | `[String, Number]` | `1` |
| Visibility | `String` | `'Visible'` |
| IsHitTestVisible | `[Boolean, String]` | `true` |

声明事件为 `ImageOpened`、`ImageFailed`。

公开成员为 `Element`、`Source`、`Stretch`、`NineGrid`、`ActualWidth`、`ActualHeight`。

模板事件处理器包括 `dragstart` → ``。

## ImageIcon

源码 [src/components/ImageIcon.vue](../src/components/ImageIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Source | `[String, Object]` | `''` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## InfoBadge

源码 [src/components/InfoBadge.vue](../src/components/InfoBadge.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Value | `[Number, String]` | `-1` |
| IconSource | `[Object, String]` | `null` |
| Style | `[Object, String]` | `''` |
| Background | `String` | `''` |
| Foreground | `String` | `''` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[Number, String]` | `1` |
| RequestedTheme | `String` | `'Default'` |
| Padding | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |

声明事件为 `update:Value`、`update:IconSource`、`update:Style`、`update:RequestedTheme`。

公开成员为 `Value`、`Style`、`IconSource`、`RequestedTheme`、`TemplateSettings`、`Element`。

## InfoBar

源码 [src/components/InfoBar.vue](../src/components/InfoBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsOpen | `[Boolean, String]` | `false` |
| Title | `String` | `''` |
| Message | `String` | `''` |
| Severity | `[String, Number]` | `'Informational'` |
| IconSource | `null` | `null` |
| IsIconVisible | `[Boolean, String]` | `true` |
| IsClosable | `[Boolean, String]` | `true` |
| CloseButtonStyle | `[String, Object]` | `'{StaticResource InfoBarCloseButtonStyle}'` |
| CloseButtonCommand | `null` | `null` |
| CloseButtonCommandParameter | `null` | `null` |
| ActionButton | `null` | `null` |
| Content | `null` | `null` |
| ContentTemplate | `null` | `null` |
| Background | `String` | `'Transparent'` |
| Foreground | `String` | `''` |
| BorderBrush | `String` | `'{ThemeResource InfoBarBorderBrush}'` |
| BorderThickness | `[String, Number]` | `'{ThemeResource InfoBarBorderThickness}'` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Top'` |
| Visibility | `String` | `'Visible'` |
| RequestedTheme | `String` | `'Default'` |
| IsEnabled | `[Boolean, String]` | `true` |

声明事件为 `update:IsOpen`、`CloseButtonClick`、`Closing`、`Closed`、`Opened`。

公开成员为 `IsOpen`、`Title`、`Message`、`Severity`、`IsIconVisible`、`IsClosable`、`IsEnabled`、`RequestedTheme`、`ActionButton`、`IconSource`、`Content`、`ContentTemplate`、`TemplateSettings`、`Background`、`Foreground`、`BorderBrush`、`BorderThickness`、`CornerRadius`、`CloseButtonStyle`、`CloseButtonCommand`、`CloseButtonCommandParameter`、`Element`。

## InfoBarPanel

源码 [src/components/InfoBarPanel.vue](../src/components/InfoBarPanel.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| HorizontalOrientationPadding | `[String, Number]` | `0` |
| VerticalOrientationPadding | `[String, Number]` | `0` |
| Margin | `[String, Number]` | `0` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## InkCanvas

源码 [src/components/InkCanvas.vue](../src/components/InkCanvas.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| InputDeviceTypes | `string\|string[]\|number` | `'Pen'` |
| IsInputEnabled | `boolean\|string` | `true` |
| InkColor | `string` | `'#000000'` |
| StrokeWidth | `number\|string` | `4` |

声明事件为 `StrokesCollected`、`StrokesErased`、`StrokesChanged`。

公开成员为 `InkPresenter`、`Clear`、`GetStrokes`、`SaveAsync`、`LoadAsync`。

模板事件处理器包括 `pointerdown` → `down`、`pointermove` → `move`、`pointerup` → `end($event)`、`pointercancel` → `end($event,false)`、`lostpointercapture` → `end($event,false)`、`pointerleave` → `stopHaptics`。

## InkToolbar

源码 [src/components/InkToolbar.vue](../src/components/InkToolbar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| TargetInkCanvas | `InkTarget \| string` | 未显式声明 |
| ActiveTool | `InkToolbarTool \| string` | `'BallpointPen'` |
| InitialControls | `string` | `'All'` |
| ButtonFlyoutPlacement | `string` | `'Auto'` |
| Labels | `Record<string,string>` | 未显式声明 |

声明事件为 `ActiveToolChanged`、`update:ActiveTool`。

公开成员为 `ActiveTool`、`TargetInkCanvas`。

## InkToolbarToolButton

源码 [src/components/InkToolbarToolButton.vue](../src/components/InkToolbarToolButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ToolKind | `InkToolbarTool` | 未显式声明 |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `Click` → `invoke`、`Opened` → `expanded=true`、`Closed` → `expanded=false`、`Click` → `current.color = paint`、`Click` → `owner.clear(); flyout?.Hide()`。

## ItemContainer

源码 [src/components/ItemContainer.vue](../src/components/ItemContainer.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsSelected | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| Width | `[String, Number]` | `undefined` |
| Height | `[String, Number]` | `undefined` |
| MinWidth | `[String, Number]` | `undefined` |
| MinHeight | `[String, Number]` | `undefined` |
| MaxWidth | `[String, Number]` | `undefined` |
| MaxHeight | `[String, Number]` | `undefined` |
| Margin | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| CornerRadius | `[String, Number]` | `''` |

声明事件为 无静态声明。

公开成员为 `IsSelected`。

模板事件处理器包括 `focus` → `soundFocus`、`pointerenter` → `onPointerEnter`、`pointerleave` → `isPointerOver = false`、`pointerdown` → `onPointerDown`、`pointerup` → `onPointerUp`、`pointercancel` → `onPointerCancel`、`lostpointercapture` → `onPointerCancel`、`click` → `onClick`、`dblclick` → `onDoubleClick`、`keydown` → `onKeyDown`、`focus` → `onFocus`、`click` → ``、`pointerdown` → ``、`keydown` → ``。

## ItemsControl

源码 [src/components/ItemsControl.vue](../src/components/ItemsControl.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[String, Array, Object]` | `null` |
| ItemTemplate | `null` | `undefined` |
| ItemTemplateSelector | `null` | `undefined` |
| ItemsPanel | `null` | `undefined` |
| IsEnabled | `[String, Boolean]` | `true` |
| IsTabStop | `[String, Boolean]` | `true` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |

声明事件为 无静态声明。

公开成员为 `Element`、`Name`、`Items`、`ItemsSource`、`ItemTemplate`、`ItemTemplateSelector`、`ItemsPanel`、`IsEnabled`、`IsTabStop`。

## ItemsRepeater

源码 [src/components/ItemsRepeater.vue](../src/components/ItemsRepeater.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[String, Array, Object]` | `null` |
| ItemTemplate | `[String, Object, Function]` | `undefined` |
| Layout | `[String, Object]` | `undefined` |
| HorizontalCacheLength | `[String, Number]` | `2` |
| VerticalCacheLength | `[String, Number]` | `2` |
| Background | `[String, Object]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Margin | `[String, Number]` | `''` |
| Width | `[String, Number]` | `undefined` |
| Height | `[String, Number]` | `undefined` |
| MinWidth | `[String, Number]` | `undefined` |
| MinHeight | `[String, Number]` | `undefined` |
| MaxWidth | `[String, Number]` | `undefined` |
| MaxHeight | `[String, Number]` | `undefined` |
| Visibility | `String` | `'Visible'` |

声明事件为 `ElementPrepared`、`ElementClearing`、`ElementIndexChanged`、`GettingFocus`、`KeyDown`。

公开成员为 `ItemsSourceView`、`ItemsSource`、`ItemTemplate`、`Layout`、`MaxWidth`、`GetElementIndex`、`TryGetElement`、`GetOrCreateElement`。

模板事件处理器包括 `focusin` → `onGettingFocus`、`keydown` → `onKeyDown`。

## ItemsRepeaterScrollHost

源码 [src/components/ItemsRepeaterScrollHost.vue](../src/components/ItemsRepeaterScrollHost.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| HorizontalAnchorRatio | `[String, Number]` | `Number.NaN` |
| VerticalAnchorRatio | `[String, Number]` | `Number.NaN` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## ItemsView

源码 [src/components/ItemsView.vue](../src/components/ItemsView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[String, Array, Object]` | `() => []` |
| ItemTemplate | `[String, Object, Function]` | `undefined` |
| ItemTemplateSelector | `[String, Object, Function]` | `undefined` |
| Layout | `[String, Object]` | `'StackLayout'` |
| SelectionMode | `String` | `'Single'` |
| SelectedItem | `null` | `undefined` |
| SelectedItems | `[String, Array]` | `() => []` |
| IsItemInvokedEnabled | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| TabNavigation | `String` | `'Once'` |
| FlowDirection | `String` | `'LeftToRight'` |
| Width | `[String, Number]` | `undefined` |
| Height | `[String, Number]` | `undefined` |
| MinWidth | `[String, Number]` | `undefined` |
| MinHeight | `[String, Number]` | `undefined` |
| MaxWidth | `[String, Number]` | `undefined` |
| MaxHeight | `[String, Number]` | `undefined` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Background | `[String, Object]` | `'Transparent'` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `'4'` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |

声明事件为 `ItemInvoked`、`SelectionChanged`、`update:SelectedItem`、`update:SelectedItems`。

公开成员为 `ItemsSource`、`SelectedItem`、`SelectedItems`、`CurrentItemIndex`、`ScrollView`、`Select`、`Deselect`、`IsSelected`、`SelectAll`、`DeselectAll`。

模板事件处理器包括 `focus` → `soundFocus`、`pointerdown` → `captureModifiers`、`keydown` → `captureModifiers`、`keyup` → `captureModifiers`、`keydown` → `onNavigationKeyDown`。

## LayoutPanel

源码 [src/components/LayoutPanel.vue](../src/components/LayoutPanel.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Layout | `[Object, String] as PropType<LayoutPanelLayout \| string \| null>` | `null` |
| Padding | `[String, Number]` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `0` |
| CornerRadius | `[String, Number]` | `0` |
| Background | `[String, Object]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Margin | `[String, Number]` | `''` |
| Visibility | `String` | `'Visible'` |
| FlowDirection | `String` | `''` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `update:Layout`。

公开成员为 `Element`、`Layout`。

## ListBox

源码 [src/components/ListBox.vue](../src/components/ListBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `[Array, String, Object]` | `() => []` |
| SelectedIndex | `[Number, String]` | `undefined` |
| SelectedItem | `null` | `undefined` |
| SelectedItems | `[Array, String]` | `undefined` |
| ItemTemplate | `[String, Object, Function]` | `undefined` |
| SelectionMode | `String` | `'Single'` |
| IsEnabled | `[Boolean, String]` | `true` |
| Padding | `[String, Number]` | `0` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |

声明事件为 `SelectionChanged`、`update:SelectedIndex`、`update:SelectedItem`、`update:SelectedItems`。

公开成员为 `SelectedIndex`、`SelectedItem`、`SelectedItems`、`Select`。

模板事件处理器包括 `focus` → `sound.focus`、`click` → `invoke(index, $event)`、`keydown` → `onItemKeyDown($event, index)`。

## ListView

源码 [src/components/ListView.vue](../src/components/ListView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| UseLayoutRounding | `boolean \| string` | `true` |
| ItemsSource | `unknown[] \| string` | `() => []` |
| IsGrouped | `boolean \| string` | 未显式声明 |
| IsItemClickEnabled | `boolean \| string` | `false` |
| CanDrag | `boolean \| string` | `false` |
| CanDragItems | `boolean \| string` | `false` |
| CanReorderItems | `boolean \| string` | `false` |
| AllowDrop | `boolean \| string` | `false` |
| AreStickyGroupHeadersEnabled | `boolean \| string` | `false` |
| SelectionMode | `ListViewSelectionMode \| string` | `'Single'` |
| SelectedItems | `unknown[] \| string` | `undefined` |
| SelectedItem | `unknown \| string` | `undefined` |
| SelectedIndex | `number \| string` | `undefined` |
| ItemContainerStyle | `ListViewItemStyle \| string` | `() => ({})` |
| ItemTemplate | `unknown` | 未显式声明 |
| HorizontalAlignment | `string` | 未显式声明 |
| VerticalAlignment | `string` | 未显式声明 |
| IsEnabled | `boolean \| string` | `true` |
| Width | `string \| number` | `''` |
| Height | `string \| number` | `''` |
| MinWidth | `string \| number` | `''` |
| MinHeight | `string \| number` | `''` |
| MaxWidth | `string \| number` | `''` |
| MaxHeight | `string \| number` | `''` |
| Margin | `string \| number` | `''` |
| Padding | `string \| number` | `''` |
| Background | `string \| object` | `''` |
| BorderBrush | `string` | `''` |
| BorderThickness | `string \| number` | `''` |
| CornerRadius | `string \| number` | `''` |

声明事件为 `Loaded`、`ContainerContentChanging`、`ItemClick`、`SelectionChanged`、`DragItemsStarting`、`DragItemsCompleted`、`DragOver`、`Drop`、`update:SelectedItems`、`update:SelectedItem`、`update:SelectedIndex`、`update:ItemsSource`。

公开成员为 `Element`、`ItemsSource`、`SelectedIndex`、`ItemTemplate`。

模板事件处理器包括 `focus` → `soundFocus`、`keydown` → `onListKeyDown`、`dragover` → `onViewportDragOver`、`drop` → `onViewportDrop`、`dragleave` → `onViewportDragLeave`、`focus` → `focusedRowKey = groupItemKeys.get(group)?.[idx]`、`click` → `onItemClick($event, item)`、`contextmenu` → `onItemContextRequested($event, item, idx, group)`、`pointerdown` → `onItemPointerDown($event, item)`、`pointermove` → `onItemPointerMove($event, idx)`、`pointerup` → `onItemPointerUp($event)`、`pointercancel` → `onItemPointerCancel($event)`、`pointerleave` → `onItemPointerLeave($event, item)`、`lostpointercapture` → `onItemLostPointerCapture($event)`、`keydown` → `onItemClick($event, item)`、`dragstart` → ``、`focus` → `focusedRowKey = itemKeys[idx]`、`contextmenu` → `onItemContextRequested($event, item, idx)`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## MediaPlayerElement

源码 [src/components/MediaPlayerElement.vue](../src/components/MediaPlayerElement.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Source | `[String, Object]` | `''` |
| AreTransportControlsEnabled | `[Boolean, String]` | `false` |
| PosterSource | `[String, Object]` | `''` |
| Stretch | `String` | `'Uniform'` |
| AutoPlay | `[Boolean, String]` | `false` |
| RenderTransform | `[String, Object]` | `null` |
| RenderTransformOrigin | `[String, Object]` | `'0,0'` |
| IsFullWindow | `[Boolean, String]` | `false` |
| TransportControls | `Object` | `null` |
| IsEnabled | `[Boolean, String]` | `true` |
| Margin | `[String, Number]` | `''` |
| Visibility | `String` | `'Visible'` |
| MaxWidth | `[String, Number]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |

声明事件为 `Loaded`、`update:IsFullWindow`。

公开成员为 `MediaPlayer`。

模板事件处理器包括 `pointermove` → `showControls`、`pointerleave` → `onRootExited`、`pointerdown` → `onRootPressed`、`pointerup` → `onRootReleased`、`pointercancel` → `onRootReleased`、`keydown` → `onTransportKeyDown`、`keyup` → `onTransportKeyUp`、`lostpointercapture` → `onRootCaptureLost`、`loadedmetadata` → `syncFromVideo`、`timeupdate` → `syncFromVideo`、`durationchange` → `syncFromVideo`、`volumechange` → `syncFromVideo`、`ratechange` → `syncOptionalPlaybackState`、`emptied` → `onMediaEmptied`、`loadeddata` → `onMediaLoaded`、`error` → `onMediaError`、`waiting` → `onBufferingStarted`、`canplay` → `onBufferingEnded`、`playing` → `onBufferingEnded`、`play` → `onPlay`、`pause` → `onPause`、`ended` → `onEnded`。

## MediaTransportControls

源码 [src/components/MediaTransportControls.vue](../src/components/MediaTransportControls.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## MenuBar

源码 [src/components/MenuBar.vue](../src/components/MenuBar.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## MenuBarItem

源码 [src/components/MenuBarItem.vue](../src/components/MenuBarItem.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## MenuFlyout

源码 [src/components/MenuFlyout.vue](../src/components/MenuFlyout.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Items | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| MenuFlyoutPresenterStyle | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| Placement | `String` | `'Bottom'` |
| ShowMode | `String` | `'Standard'` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| AreOpenCloseAnimationsEnabled | `[Boolean, String]` | `true` |
| ShouldConstrainToRootBounds | `[Boolean, String]` | `true` |
| AllowFocusOnInteraction | `[Boolean, String]` | `true` |
| AllowFocusWhenDisabled | `[Boolean, String]` | `false` |
| OverlayInputPassThroughElement | `null as unknown as PropType<unknown>` | `undefined as unknown` |

声明事件为 `Opening`、`Opened`、`Closing`、`Closed`、`update:Items`、`update:MenuFlyoutPresenterStyle`、`update:Placement`、`update:ShowMode`、`update:LightDismissOverlayMode`、`update:AreOpenCloseAnimationsEnabled`、`update:ShouldConstrainToRootBounds`、`update:AllowFocusOnInteraction`、`update:AllowFocusWhenDisabled`、`update:OverlayInputPassThroughElement`。

公开成员为 `Items`、`ShowAt`、`Hide`、`IsOpen`、`Target`、`IsConstrainedToRootBounds`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## NavigationView

源码 [src/components/NavigationView.vue](../src/components/NavigationView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| PaneDisplayMode | `String` | `'Auto'` |
| SelectedItem | `[Object, String, Number]` | `null` |
| MenuItems | `[Array, String]` | `() => []` |
| MenuItemsSource | `[Array, Object, String]` | `null` |
| FooterMenuItems | `[Array, String]` | `() => []` |
| FooterMenuItemsSource | `[Array, Object, String]` | `null` |
| IsBackButtonVisible | `String` | `'Auto'` |
| IsBackEnabled | `[Boolean, String]` | `false` |
| IsSettingsVisible | `[Boolean, String]` | `true` |
| IsPaneToggleButtonVisible | `[Boolean, String]` | `true` |
| IsPaneOpen | `[Boolean, String]` | `true` |
| IsPaneVisible | `[Boolean, String]` | `true` |
| OpenPaneLength | `[Number, String]` | `320` |
| CompactPaneLength | `[Number, String]` | `48` |
| CompactModeThresholdWidth | `[Number, String]` | `641` |
| ExpandedModeThresholdWidth | `[Number, String]` | `1008` |
| PaneTitle | `String` | `''` |
| Header | `[String, Number, Object]` | `''` |
| HeaderTemplate | `[Object, Function, String]` | `null` |
| PaneToggleButtonStyle | `[Object, String]` | `null` |
| MenuItemTemplate | `[Object, Function, String]` | `null` |
| MenuItemTemplateSelector | `[Object, Function, String]` | `null` |
| MenuItemContainerStyle | `[Object, String]` | `null` |
| MenuItemContainerStyleSelector | `[Object, Function, String]` | `null` |
| AutoSuggestBox | `[Object, String]` | `null` |
| PaneFooter | `[Object, String]` | `null` |
| PaneHeader | `[Object, String]` | `null` |
| PaneCustomContent | `[Object, String]` | `null` |
| ContentOverlay | `[Object, String]` | `null` |
| AlwaysShowHeader | `[Boolean, String]` | `true` |
| SelectionFollowsFocus | `String` | `'Disabled'` |
| ShoulderNavigationEnabled | `String` | `'Never'` |
| OverflowLabelMode | `String` | `'MoreLabel'` |
| IsTitleBarAutoPaddingEnabled | `[Boolean, String]` | `true` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| Background | `[String, Object]` | `'Transparent'` |
| Content | `null` | `undefined` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |

声明事件为 `update:SelectedItem`、`update:IsPaneOpen`、`SelectionChanged`、`ItemInvoked`、`DisplayModeChanged`、`BackRequested`、`PaneOpening`、`PaneOpened`、`PaneClosing`、`PaneClosed`、`Expanding`、`Collapsed`。

公开成员为 `DisplayMode`、`SettingsItem`、`TemplateSettings`、`MenuItemFromContainer`、`ContainerFromMenuItem`、`Expand`、`Collapse`。

模板事件处理器包括 `keydown` → `onNavigationKeydown`、`focusin` → `onNavigationFocusIn`、`pointerdown` → `onNavigationPointerDown`、`click` → `onBackClick`、`pointerenter` → `commandIconInput.PointerEntered`、`pointerdown` → `onBackDown`、`pointerup` → `onBackUp`、`pointercancel` → `onBackLeave`、`pointerleave` → `onBackLeave`、`keydown` → `commandIconInput.KeyDown`、`keyup` → `commandIconInput.KeyUp`、`focusout` → `commandIconInput.LostFocus`、`click` → `toggleMoreFlyout`、`click` → `toggleCompact`、`pointerdown` → `onHamburgerDown`、`pointerup` → `onHamburgerUp`、`pointerleave` → `onHamburgerLeave`、`pointercancel` → `onHamburgerLeave`、`click` → `onPaneSearchButtonClick`。

## NumberBox

源码 [src/components/NumberBox.vue](../src/components/NumberBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| RequestedTheme | `string` | 未显式声明 |
| Value | `number \| string` | `Number.NaN` |
| Text | `string` | `''` |
| Minimum | `number \| string` | `Number.NEGATIVE_INFINITY` |
| Maximum | `number \| string` | `Number.POSITIVE_INFINITY` |
| SmallChange | `number \| string` | `1` |
| LargeChange | `number \| string` | `10` |
| Header | `unknown` | `() => ''` |
| HeaderTemplate | `unknown \| null` | `undefined` |
| Description | `string` | `''` |
| PlaceholderText | `string` | `''` |
| InputScope | `string` | `'Decimal'` |
| SelectionFlyout | `unknown \| null` | `undefined` |
| SelectionHighlightColor | `string` | `''` |
| TextReadingOrder | `string` | `'Default'` |
| PreventKeyboardDisplayOnProgrammaticFocus | `boolean \| string` | `false` |
| NumberFormatter | `NumberFormatter \| string \| null` | `null` |
| SpinButtonPlacementMode | `SpinPlacement \| string` | `'Hidden'` |
| ValidationMode | `ValidationMode \| string` | `'InvalidInputOverwritten'` |
| IsWrapEnabled | `boolean \| string` | `false` |
| AcceptsExpression | `boolean \| string` | `false` |
| IsEnabled | `boolean \| string` | `true` |
| TextAlignment | `TextAlignment \| string` | `'Left'` |
| MinWidth | `number \| string` | `64` |
| MinHeight | `number \| string` | `''` |
| MaxWidth | `number \| string` | `''` |
| MaxHeight | `number \| string` | `''` |
| VerticalAlignment | `string` | `'Stretch'` |
| HorizontalAlignment | `string` | `'Stretch'` |
| Width | `number \| string` | `''` |
| Margin | `number \| string` | `''` |

声明事件为 `update:Value`、`update:Text`、`ValueChanged`。

公开成员为 `Value`、`Text`、`NumberFormatter`、`Header`、`HeaderTemplate`、`SpinButtonPlacementMode`、`Minimum`、`Maximum`、`SmallChange`、`LargeChange`、`ValidationMode`、`IsWrapEnabled`、`AcceptsExpression`、`IsEnabled`、`Element`、`Focus`。

模板事件处理器包括 `focus` → `soundFocus`、`keyup` → `onKeyup`、`wheel` → `onWheel`、`pointerdown` → ``。

## Page

源码 [src/components/Page.vue](../src/components/Page.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## PagerControl

源码 [src/components/PagerControl.vue](../src/components/PagerControl.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| DisplayMode | `PagerControlDisplayMode \| string` | `'Auto'` |
| NumberOfPages | `number \| string` | `0` |
| SelectedPageIndex | `number \| string` | `0` |
| FirstButtonVisibility | `PagerControlButtonVisibility \| string` | `'Visible'` |
| PreviousButtonVisibility | `PagerControlButtonVisibility \| string` | `'Visible'` |
| NextButtonVisibility | `PagerControlButtonVisibility \| string` | `'Visible'` |
| LastButtonVisibility | `PagerControlButtonVisibility \| string` | `'Visible'` |
| FirstButtonCommand | `object \| string` | 未显式声明 |
| PreviousButtonCommand | `object \| string` | 未显式声明 |
| NextButtonCommand | `object \| string` | 未显式声明 |
| LastButtonCommand | `object \| string` | 未显式声明 |
| PagerInputCommand | `object \| string` | 未显式声明 |
| FirstButtonStyle | `string` | 未显式声明 |
| PreviousButtonStyle | `string` | 未显式声明 |
| NextButtonStyle | `string` | 未显式声明 |
| LastButtonStyle | `string` | 未显式声明 |
| ButtonPanelAlwaysShowFirstLastPageIndex | `boolean \| string` | `true` |
| PrefixText | `string` | 未显式声明 |
| SuffixText | `string` | 未显式声明 |
| SelectedIndexChanged | `string` | 未显式声明 |
| Margin | `string \| number` | 未显式声明 |
| Width | `string \| number` | 未显式声明 |
| Height | `string \| number` | 未显式声明 |
| MinWidth | `string \| number` | 未显式声明 |
| MaxWidth | `string \| number` | 未显式声明 |
| MinHeight | `string \| number` | 未显式声明 |
| MaxHeight | `string \| number` | 未显式声明 |
| HorizontalAlignment | `string` | 未显式声明 |
| VerticalAlignment | `string` | 未显式声明 |
| Visibility | `string` | 未显式声明 |
| IsEnabled | `boolean \| string` | `true` |

声明事件为 `update:SelectedPageIndex`、`SelectedIndexChanged`。

公开成员为 `SelectedPageIndex`、`NumberOfPages`、`TemplateSettings`。

模板事件处理器包括 `focus` → `soundFocus`、`keydown` → `keyDown`、`Click` → `navigate(entry.Key)`、`Click` → `change(page - 1)`、`update:Value` → `value => input(value - 1)`、`SelectionChanged` → `(sender: { SelectedIndex: number }) => input(sender.SelectedIndex)`。

## ParallaxView

源码 [src/components/ParallaxView.vue](../src/components/ParallaxView.vue)。

声明事件为 无静态声明。

公开成员为 `RefreshAutomaticHorizontalOffsets`、`RefreshAutomaticVerticalOffsets`、`ActualWidth`、`ActualHeight`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## PasswordBox

源码 [src/components/PasswordBox.vue](../src/components/PasswordBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Password | `string` | `''` |
| Header | `string` | `''` |
| HeaderTemplate | `unknown` | 未显式声明 |
| Description | `string` | `''` |
| PlaceholderText | `string` | `''` |
| ContextFlyout | `unknown` | 未显式声明 |
| SelectionFlyout | `unknown` | 未显式声明 |
| PasswordChar | `string` | `'\u25CF'` |
| PasswordRevealMode | `string` | `'Peek'` |
| MaxLength | `number \| string` | `0` |
| IsEnabled | `boolean \| string` | `true` |
| InputScope | `string` | `'Password'` |
| SelectionHighlightColor | `string` | `''` |
| PreventKeyboardDisplayOnProgrammaticFocus | `boolean \| string` | 未显式声明 |
| Width | `number \| string` | `''` |
| Height | `number \| string` | `''` |
| MinWidth | `number \| string` | `64` |
| MaxWidth | `number \| string` | `''` |
| Margin | `number \| string` | `''` |
| Padding | `number \| string` | `''` |
| HorizontalAlignment | `string` | `''` |
| VerticalAlignment | `string` | `''` |
| Background | `string` | `''` |
| BorderBrush | `string` | `''` |
| BorderThickness | `number \| string` | `1` |
| CornerRadius | `number \| string` | `4` |
| FontFamily | `string` | `''` |
| FontSize | `number \| string` | `14` |
| FontWeight | `number \| string` | `400` |
| Foreground | `string` | `''` |

声明事件为 `update:Password`、`PasswordChanging`、`PasswordChanged`、`GotFocus`、`LostFocus`、`Paste`、`KeyDown`、`ContextMenuOpening`。

公开成员为 `Password`、`PasswordChar`、`PasswordRevealMode`、`IsEnabled`、`Focus`、`SelectAll`、`PasteFromClipboard`、`ContextFlyout`、`SelectionFlyout`、`Element`。

模板事件处理器包括 `focus` → `soundFocus`。

## PathIcon

源码 [src/components/PathIcon.vue](../src/components/PathIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Data | `[String, Object]` | `null` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## PersonPicture

源码 [src/components/PersonPicture.vue](../src/components/PersonPicture.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| BadgeNumber | `[String, Number]` | `0` |
| BadgeGlyph | `String` | `''` |
| BadgeImageSource | `[String, Object]` | `null` |
| BadgeText | `String` | `''` |
| IsGroup | `[Boolean, String]` | `false` |
| Contact | `[Object, String]` | `null` |
| DisplayName | `String` | `''` |
| Initials | `String` | `''` |
| PreferSmallImage | `[Boolean, String]` | `false` |
| ProfilePicture | `[String, Object]` | `null` |
| Width | `[String, Number]` | `96` |
| Height | `[String, Number]` | `96` |
| Foreground | `String` | `'{ThemeResource PersonPictureForegroundThemeBrush}'` |
| Background | `String` | `'{ThemeResource PersonPictureEllipseFillThemeBrush}'` |
| BorderBrush | `String` | `'{ThemeResource PersonPictureEllipseFillStrokeBrush}'` |
| BorderThickness | `[String, Number]` | `'{ThemeResource PersonPictureEllipseStrokeThickness}'` |
| FontFamily | `String` | `'{ThemeResource ContentControlThemeFontFamily}'` |
| FontWeight | `[String, Number]` | `'SemiBold'` |
| IsTabStop | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsHitTestVisible | `[Boolean, String]` | `true` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Margin | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `update:BadgeNumber`、`update:BadgeGlyph`、`update:BadgeImageSource`、`update:BadgeText`、`update:IsGroup`、`update:Contact`、`update:DisplayName`、`update:Initials`、`update:PreferSmallImage`、`update:ProfilePicture`、`update:Width`、`update:Height`、`update:Foreground`、`update:Background`、`update:BorderBrush`、`update:BorderThickness`、`update:FontFamily`、`update:FontWeight`、`update:IsTabStop`、`update:IsEnabled`、`update:IsHitTestVisible`、`update:HorizontalAlignment`、`update:VerticalAlignment`、`update:Margin`、`update:MinWidth`、`update:MinHeight`、`update:MaxWidth`、`update:MaxHeight`、`update:Visibility`、`update:Opacity`。

公开成员为 `BadgeNumber`、`BadgeGlyph`、`BadgeImageSource`、`BadgeText`、`IsGroup`、`Contact`、`DisplayName`、`Initials`、`PreferSmallImage`、`ProfilePicture`、`Width`、`Height`、`ActualWidth`、`ActualHeight`、`TemplateSettings`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## PickerColumn

源码 [src/components/PickerColumn.vue](../src/components/PickerColumn.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Items | `[Array, String]` | `() => []` |
| SelectedIndex | `[Number, String]` | `0` |
| ShouldLoop | `[Boolean, String]` | `true` |
| IsEnabled | `[Boolean, String]` | `true` |
| AutomationName | `String` | `''` |
| UpLabel | `String` | `''` |
| DownLabel | `String` | `''` |

声明事件为 `update:SelectedIndex`、`SelectionChanged`。

公开成员为 `SelectedIndex`、`Flush`、`GetSelectedIndex`、`GetPendingIndex`、`Focus`、`ContainsFocus`。

## PipsPager

源码 [src/components/PipsPager.vue](../src/components/PipsPager.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| NumberOfPages | `[Number, String]` | `-1` |
| SelectedPageIndex | `[Number, String]` | `0` |
| MaxVisiblePips | `[Number, String]` | `5` |
| Orientation | `String` | `'Horizontal'` |
| PreviousButtonVisibility | `String` | `'Collapsed'` |
| NextButtonVisibility | `String` | `'Collapsed'` |
| PreviousButtonStyle | `[String, Object]` | `'{StaticResource PipsPagerPreviousPageButtonStyle}'` |
| NextButtonStyle | `[String, Object]` | `'{StaticResource PipsPagerNextPageButtonStyle}'` |
| SelectedPipStyle | `[String, Object]` | `'{StaticResource PipsPagerSelectedPipButtonStyle}'` |
| NormalPipStyle | `[String, Object]` | `'{StaticResource PipsPagerNormalPipButtonStyle}'` |
| WrapMode | `String` | `'None'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| Background | `String` | `'Transparent'` |
| Width | `[Number, String]` | `''` |
| Height | `[Number, String]` | `''` |
| MinWidth | `[Number, String]` | `''` |
| MinHeight | `[Number, String]` | `''` |
| MaxWidth | `[Number, String]` | `''` |
| MaxHeight | `[Number, String]` | `''` |
| Margin | `[Number, String]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Top'` |
| FlowDirection | `String` | `'LeftToRight'` |

声明事件为 `SelectedIndexChanged`、`update:SelectedPageIndex`。

公开成员为 `NumberOfPages`、`SelectedPageIndex`、`MaxVisiblePips`、`Orientation`、`PreviousButtonVisibility`、`NextButtonVisibility`、`PreviousButtonStyle`、`NextButtonStyle`、`SelectedPipStyle`、`NormalPipStyle`、`WrapMode`、`IsEnabled`、`TemplateSettings`。

模板事件处理器包括 `pointerenter` → `OnPointerEntered`、`pointerleave` → `OnPointerExited`、`pointercancel` → `OnPointerCanceled`、`pointerdown` → `OnPointerPressed`、`focusin` → `soundFocus($event); OnGotFocus()`、`focusout` → `OnLostFocus`、`keydown` → `OnKeyDown`。

## Pivot

源码 [src/components/Pivot.vue](../src/components/Pivot.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Title | `null as unknown as PropType<unknown>` | `null` |
| TitleTemplate | `null as unknown as PropType<unknown>` | `null` |
| HeaderTemplate | `null as unknown as PropType<unknown>` | `null` |
| LeftHeader | `null as unknown as PropType<unknown>` | `null` |
| LeftHeaderTemplate | `null as unknown as PropType<unknown>` | `null` |
| RightHeader | `null as unknown as PropType<unknown>` | `null` |
| RightHeaderTemplate | `null as unknown as PropType<unknown>` | `null` |
| ItemsSource | `null as unknown as PropType<unknown>` | `null` |
| ItemTemplate | `null as unknown as PropType<unknown>` | `null` |
| ItemsPanel | `null as unknown as PropType<unknown>` | `null` |
| SelectedIndex | `null as unknown as PropType<unknown>` | `undefined` |
| SelectedItem | `null as unknown as PropType<unknown>` | `undefined` |
| IsLocked | `null as unknown as PropType<unknown>` | `false` |
| IsHeaderItemsCarouselEnabled | `null as unknown as PropType<unknown>` | `true` |
| HeaderFocusVisualPlacement | `null as unknown as PropType<unknown>` | `'ItemHeaders'` |
| IsEnabled | `null as unknown as PropType<unknown>` | `true` |
| IsTabStop | `null as unknown as PropType<unknown>` | `false` |
| Visibility | `null as unknown as PropType<unknown>` | `'Visible'` |
| Background | `null as unknown as PropType<unknown>` | `'{ThemeResource PivotBackground}'` |
| Foreground | `null as unknown as PropType<unknown>` | `''` |
| Margin | `null as unknown as PropType<unknown>` | `0` |
| Padding | `null as unknown as PropType<unknown>` | `0` |
| Width | `null as unknown as PropType<unknown>` | `''` |
| Height | `null as unknown as PropType<unknown>` | `''` |
| MinWidth | `null as unknown as PropType<unknown>` | `''` |
| MinHeight | `null as unknown as PropType<unknown>` | `''` |
| MaxWidth | `null as unknown as PropType<unknown>` | `''` |
| MaxHeight | `null as unknown as PropType<unknown>` | `''` |
| HorizontalAlignment | `null as unknown as PropType<unknown>` | `'Stretch'` |
| VerticalAlignment | `null as unknown as PropType<unknown>` | `'Stretch'` |
| FlowDirection | `null as unknown as PropType<unknown>` | `''` |
| RequestedTheme | `null as unknown as PropType<unknown>` | `'Default'` |
| Opacity | `null as unknown as PropType<unknown>` | `1` |
| IsHitTestVisible | `null as unknown as PropType<unknown>` | `true` |

声明事件为 `SelectionChanged`、`PivotItemLoading`、`PivotItemLoaded`、`PivotItemUnloading`、`PivotItemUnloaded`、`update:SelectedIndex`、`update:SelectedItem`。

公开成员为 `SelectedIndex`、`SelectedItem`、`Items`、`IsLocked`、`IsHeaderItemsCarouselEnabled`、`ActualWidth`、`ActualHeight`、`ContainerFromIndex`、`IndexFromContainer`、`Focus`。

模板事件处理器包括 `keydown` → `onKeyDown`、`focusin` → `soundFocus($event); onFocusChanged($event)`、`focusout` → `onFocusChanged`、`pointerdown` → `onPointerDown`、`pointermove` → `onPointerMove`、`pointerup` → `onPointerUp`、`pointercancel` → `cancelGesture`、`lostpointercapture` → `onLostPointerCapture`、`pointerenter` → `onHeaderPointerEnter`、`pointerleave` → `onHeaderPointerLeave`、`scroll` → `updateNavigationButtons`、`focus` → `focusedKey = item.key`、`keydown` → `onHeaderKeyDown($event)`、`pointerdown` → `onHeaderPressed($event, item.key)`、`pointerup` → `clearPressedHeader`、`pointercancel` → `clearPressedHeader`、`lostpointercapture` → `clearPressedHeader`、`pointerenter` → `hoveredKey = isHoverPointer($event) ? item.key : null`、`pointerleave` → `hoveredKey = null`。

## PivotItem

源码 [src/components/PivotItem.vue](../src/components/PivotItem.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Header | `null as unknown as PropType<unknown>` | `null as unknown` |
| Content | `null as unknown as PropType<unknown>` | `null as unknown` |
| ContentTemplate | `null as unknown as PropType<unknown>` | `null as unknown` |
| Background | `null as unknown as PropType<unknown>` | `'{ThemeResource PivotItemBackground}' as unknown` |
| Foreground | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Margin | `null as unknown as PropType<unknown>` | `'{ThemeResource PivotItemMargin}' as unknown` |
| Padding | `null as unknown as PropType<unknown>` | `0 as unknown` |
| HorizontalContentAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| VerticalContentAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| IsEnabled | `null as unknown as PropType<unknown>` | `true as unknown` |
| IsTabStop | `null as unknown as PropType<unknown>` | `false as unknown` |
| Visibility | `null as unknown as PropType<unknown>` | `'Visible' as unknown` |
| Width | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Height | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MinWidth | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MinHeight | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MaxWidth | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MaxHeight | `null as unknown as PropType<unknown>` | `'' as unknown` |
| HorizontalAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| VerticalAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| Opacity | `null as unknown as PropType<unknown>` | `1 as unknown` |
| IsHitTestVisible | `null as unknown as PropType<unknown>` | `true as unknown` |
| AccessKey | `null as unknown as PropType<unknown>` | `'' as unknown` |

声明事件为 无静态声明。

公开成员为 `pivotItemIdentityKey`、`ActualWidth`、`ActualHeight`、`Focus`、`InvokeAccessKey`。

## Popup

源码 [src/components/Popup.vue](../src/components/Popup.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsOpen | `[Boolean, String]` | `undefined` |
| Child | `[Object, String]` | `undefined` |
| Shadow | `[Object, String]` | `null` |
| Translation | `[Object, String]` | `() => ({ X: 0, Y: 0, Z: 0 })` |
| HorizontalOffset | `[Number, String]` | `0` |
| VerticalOffset | `[Number, String]` | `0` |
| IsLightDismissEnabled | `[Boolean, String]` | `false` |
| LightDismissOverlayMode | `String` | `'Off'` |
| ShouldConstrainToRootBounds | `[Boolean, String]` | `true` |
| PlacementTarget | `[Object, String]` | `null` |
| DesiredPlacement | `String` | `'Auto'` |
| RequestedTheme | `String` | `'Default'` |
| FlowDirection | `String` | `'LeftToRight'` |

声明事件为 `update:IsOpen`、`update:Child`、`update:Shadow`、`update:Translation`、`Opened`、`Closed`、`ActualPlacementChanged`。

公开成员为 `IsOpen`、`ActualPlacement`、`HorizontalOffset`、`VerticalOffset`、`PlacementTarget`、`DesiredPlacement`、`IsLightDismissEnabled`、`LightDismissOverlayMode`、`RequestedTheme`、`FlowDirection`、`ShouldConstrainToRootBounds`、`IsConstrainedToRootBounds`、`Child`、`Shadow`、`Translation`、`Element`。

模板事件处理器包括 `pointerdown` → `DismissPopup`。

## ProgressBar

源码 [src/components/ProgressBar.vue](../src/components/ProgressBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Value | `[Number, String]` | `0` |
| Minimum | `[Number, String]` | `0` |
| Maximum | `[Number, String]` | `100` |
| IsIndeterminate | `[Boolean, String]` | `false` |
| ShowError | `[Boolean, String]` | `false` |
| ShowPaused | `[Boolean, String]` | `false` |
| Width | `[Number, String]` | `''` |
| Height | `[Number, String]` | `''` |
| MinWidth | `[Number, String]` | `0` |
| MinHeight | `[Number, String]` | `3` |
| MaxWidth | `[Number, String]` | `''` |
| MaxHeight | `[Number, String]` | `''` |
| Margin | `[Number, String]` | `''` |
| Padding | `[Number, String]` | `0` |
| BorderThickness | `[Number, String]` | `0` |
| BorderBrush | `[String, Object]` | `'{ThemeResource ProgressBarBorderBrush}'` |
| Background | `[String, Object]` | `'{ThemeResource ProgressBarBackground}'` |
| Foreground | `[String, Object]` | `'{ThemeResource ProgressBarForeground}'` |
| CornerRadius | `[Number, String]` | `1.5` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Center'` |
| Visibility | `String` | `'Visible'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| IsHitTestVisible | `[Boolean, String]` | `true` |

声明事件为 `update:Value`、`update:Minimum`、`update:Maximum`、`update:Background`、`update:Foreground`、`update:IsIndeterminate`、`update:ShowError`、`update:ShowPaused`、`ValueChanged`。

公开成员为 `Value`、`Minimum`、`Maximum`、`IsIndeterminate`、`ShowError`、`ShowPaused`、`Background`、`Foreground`、`TemplateSettings`。

## ProgressRing

源码 [src/components/ProgressRing.vue](../src/components/ProgressRing.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsActive | `[Boolean, String]` | `true` |
| IsIndeterminate | `[Boolean, String]` | `true` |
| DeterminateSource | `Object` | `null` |
| IndeterminateSource | `Object` | `null` |
| Value | `[Number, String]` | `0` |
| Minimum | `[Number, String]` | `0` |
| Maximum | `[Number, String]` | `100` |
| Width | `[Number, String]` | `32` |
| Height | `[Number, String]` | `32` |
| MinWidth | `[Number, String]` | `16` |
| MinHeight | `[Number, String]` | `16` |
| MaxWidth | `[Number, String]` | `''` |
| MaxHeight | `[Number, String]` | `''` |
| Margin | `[Number, String]` | `''` |
| Foreground | `[String, Object]` | `'{ThemeResource ProgressRingForegroundThemeBrush}'` |
| Background | `[String, Object]` | `'{ThemeResource ProgressRingBackgroundThemeBrush}'` |
| HorizontalAlignment | `String` | `'Center'` |
| VerticalAlignment | `String` | `'Center'` |
| IsHitTestVisible | `[Boolean, String]` | `false` |
| IsTabStop | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |

声明事件为 `ValueChanged`、`update:Value`、`update:Minimum`、`update:Maximum`、`update:IsActive`、`update:IsIndeterminate`、`update:Background`、`update:Foreground`。

公开成员为 `Value`、`Minimum`、`Maximum`、`IsActive`、`IsIndeterminate`、`Background`、`Foreground`、`TemplateSettings`。

## RadialGradientBrush

源码 [src/components/RadialGradientBrush.vue](../src/components/RadialGradientBrush.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## RadioButton

源码 [src/components/RadioButton.vue](../src/components/RadioButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `[String, Number]` | `''` |
| IsChecked | `[Boolean, String]` | `undefined` |
| IsEnabled | `[Boolean, String]` | `true` |
| GroupName | `String` | `''` |
| Tag | `[String, Number, Boolean, Object]` | `undefined` |
| name | `String` | `''` |
| Header | `String` | `''` |
| ItemsSource | `[Array, String]` | `() => []` |
| SelectedIndex | `[Number, String]` | `undefined` |
| SelectedItem | `null` | `undefined` |
| MaxColumns | `[Number, String]` | `1` |
| Margin | `String` | `''` |
| value | `[String, Number, Boolean, Object]` | `undefined` |
| modelValue | `[String, Number, Boolean, Object]` | `undefined` |

声明事件为 `update:IsChecked`、`Checked`、`Unchecked`、`update:modelValue`、`update:SelectedIndex`、`update:SelectedItem`、`SelectionChanged`。

公开成员为 `Name`、`IsChecked`、`Content`、`Tag`、`IsEnabled`、`GroupName`。

模板事件处理器包括 `focus` → `sound.focus`、`change` → `selectFromInput(index, $event)`、`change` → `check`、`keydown` → `group?.navigate?.(groupIndex, $event)`。

## RadioButtons

源码 [src/components/RadioButtons.vue](../src/components/RadioButtons.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Header | `[String, Number]` | `''` |
| ItemsSource | `[Array, String]` | `() => []` |
| SelectedIndex | `[Number, String]` | `undefined` |
| SelectedItem | `null` | `undefined` |
| MaxColumns | `[Number, String]` | `1` |
| IsEnabled | `[Boolean, String]` | `true` |
| Margin | `String` | `''` |
| DisplayMemberPath | `[String, Number]` | `''` |

声明事件为 `update:SelectedIndex`、`update:SelectedItem`、`SelectionChanged`。

公开成员为 `SelectedIndex`、`SelectedItem`、`Header`、`IsEnabled`。

## Rating

源码 [src/components/Rating.vue](../src/components/Rating.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Value | `[Number, String]` | `noValueSetSentinel` |
| MaxRating | `[Number, String]` | `5` |
| PlaceholderValue | `[Number, String]` | `noValueSetSentinel` |
| Caption | `String` | `''` |
| InitialSetValue | `[Number, String]` | `1` |
| IsClearEnabled | `[Boolean, String]` | `true` |
| IsReadOnly | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| Width | `[String, Number]` | `''` |
| modelValue | `Number` | `undefined` |
| max | `Number` | `undefined` |
| disabled | `Boolean` | `false` |

声明事件为 `update:Value`、`ValueChanged`、`update:modelValue`。

公开成员为 `Value`、`Caption`、`PlaceholderValue`、`IsReadOnly`、`IsClearEnabled`、`IsEnabled`、`Element`。

模板事件处理器包括 `focus` → `sound.focus`、`keydown` → `onKeyDown`、`pointerenter` → `onPointerEnter`、`pointermove` → `onPointerMove`、`pointerleave` → `onPointerLeave`、`pointercancel` → `onPointerCancel`、`lostpointercapture` → `onPointerCaptureLost`、`pointerdown` → `onPointerDown`、`pointerup` → `onPointerUp`。

## Rectangle

源码 [src/components/Rectangle.vue](../src/components/Rectangle.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Fill | `[String, Object]` | `''` |
| Stroke | `[String, Object]` | `''` |
| StrokeThickness | `[String, Number]` | `''` |
| Stretch | `String` | `'Fill'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| RadiusX | `[String, Number]` | `''` |
| RadiusY | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |

声明事件为 `update:Fill`、`update:Stroke`。

公开成员为 `Fill`、`Stroke`、`Element`、`ActualSize`、`ActualWidth`、`ActualHeight`。

## RefreshContainer

源码 [src/components/RefreshContainer.vue](../src/components/RefreshContainer.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Visualizer | `[String, Object]` | `''` |
| Content | `[String, Number, Object]` | `''` |
| PullDirection | `String` | `'TopToBottom'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| HorizontalContentAlignment | `String` | `'Left'` |
| VerticalContentAlignment | `String` | `'Top'` |
| Background | `String` | `'{ThemeResource RefreshContainerBackgroundBrush}'` |
| Foreground | `String` | `'{ThemeResource RefreshContainerForegroundBrush}'` |
| IsEnabled | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |

声明事件为 `RefreshRequested`。

公开成员为 `RequestRefresh`、`Visualizer`。

模板事件处理器包括 `pointerdown` → `onPointerDown`、`pointermove` → `onPointerMove`、`pointerup` → `onPointerUp`、`pointercancel` → `cancelGesture`、`lostpointercapture` → `onLostPointerCapture`、`scroll` → `updateScrollBoundary`。

## RefreshVisualizer

源码 [src/components/RefreshVisualizer.vue](../src/components/RefreshVisualizer.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Orientation | `String` | `'Auto'` |
| Content | `[String, Object]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Background | `String` | `'{ThemeResource RefreshVisualizerBackground}'` |
| Foreground | `String` | `'{ThemeResource RefreshVisualizerForeground}'` |
| IsEnabled | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |

声明事件为 `RefreshRequested`、`RefreshStateChanged`。

公开成员为 `RequestRefresh`、`State`、`Content`。

## RelativePanel

源码 [src/components/RelativePanel.vue](../src/components/RelativePanel.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Background | `String` | `''` |
| BackgroundSizing | `String` | `'InnerBorderEdge'` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `0` |
| CornerRadius | `[String, Number]` | `0` |
| Padding | `[String, Number]` | `0` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## RepeatButton

源码 [src/components/RepeatButton.vue](../src/components/RepeatButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `''` |
| IsEnabled | `[Boolean, String]` | `true` |
| ContentTemplate | `null` | `undefined` |
| ContentTransitions | `null` | `undefined` |
| RequestedTheme | `String` | `'Default'` |
| Delay | `[Number, String]` | `500` |
| Interval | `[Number, String]` | `33` |
| ClickMode | `String` | `'Press'` |

声明事件为 `Click`。

公开成员为 `Content`、`ContentTemplate`、`ContentTransitions`、`IsEnabled`、`Delay`、`Interval`、`RequestedTheme`、`Command`、`CommandParameter`、`Name`、`Element`、`IsPressed`、`Focus`。

## RichEditBox

源码 [src/components/RichEditBox.vue](../src/components/RichEditBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| AcceptsReturn | `boolean` | `true` |
| CharacterCasing | `CharacterCasing` | `'Normal'` |
| ClipboardCopyFormat | `ClipboardCopyFormat` | `'AllFormats'` |
| Description | `string` | `''` |
| DesiredCandidateWindowAlignment | `CandidateWindowAlignment` | `'Default'` |
| DisabledFormattingAccelerators | `DisabledFormattingAccelerators` | `'None'` |
| FontFamily | `string` | `''` |
| FontSize | `number \| string` | `''` |
| FontWeight | `number \| string` | `''` |
| FontStyle | `string` | `'Normal'` |
| Header | `string` | `''` |
| HeaderPlacement | `HeaderPlacement` | `'Top'` |
| HeaderTemplate | `unknown \| null` | `undefined` |
| HorizontalTextAlignment | `TextAlignment` | `'Left'` |
| InputScope | `string` | `'Default'` |
| IsColorFontEnabled | `boolean` | `true` |
| IsReadOnly | `boolean` | `false` |
| IsEnabled | `boolean` | `true` |
| IsSpellCheckEnabled | `boolean` | `true` |
| IsTextPredictionEnabled | `boolean` | `true` |
| MaxLength | `number` | `0` |
| PlaceholderText | `string` | `''` |
| PreventKeyboardDisplayOnProgrammaticFocus | `boolean` | `false` |
| ProofingMenuFlyout | `unknown \| null` | `undefined` |
| SelectionFlyout | `unknown \| null` | `undefined` |
| ContextFlyout | `unknown \| null` | `undefined` |
| SelectionHighlightColor | `string` | `''` |
| SelectionHighlightColorWhenNotFocused | `string` | `''` |
| TextAlignment | `TextAlignment` | `'Left'` |
| TextReadingOrder | `TextReadingOrder` | `'DetectFromContent'` |
| TextWrapping | `TextWrapping` | `'Wrap'` |
| Width | `number \| string` | `''` |
| Height | `number \| string` | `''` |
| MinHeight | `number \| string` | `''` |

声明事件为 `TextChanged`、`SelectionChanged`、`SelectionChanging`、`ContextMenuOpening`、`Paste`、`CopyingToClipboard`、`CuttingToClipboard`、`TextChanging`、`TextCompositionStarted`、`TextCompositionChanged`、`TextCompositionEnded`、`CandidateWindowBoundsChanged`、`GotFocus`、`LostFocus`、`Loaded`、`Unloaded`。

公开成员为 `xamlControlIdentityKey`、`Focus`、`Document`、`TextDocument`、`SelectionFlyout`、`ContextFlyout`、`Foreground`、`Background`。

模板事件处理器包括 `focus` → `soundFocus`。

## RichTextBlock

源码 [src/components/RichTextBlock.vue](../src/components/RichTextBlock.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| OverflowContentTarget | `[String,Object]` | `null` |
| FontFamily | `String` | `''` |
| FontSize | `[String,Number]` | `14` |
| FontStyle | `String` | `''` |
| FontWeight | `[String,Number]` | `''` |
| FontStretch | `String` | `''` |
| Foreground | `[String,Object]` | `'{ThemeResource TextFillColorPrimaryBrush}'` |
| IsTextSelectionEnabled | `[Boolean,String]` | `true` |
| SelectionHighlightColor | `[String,Object]` | `''` |
| TextAlignment | `String` | `'Left'` |
| HorizontalTextAlignment | `String` | `''` |
| CharacterSpacing | `[String,Number]` | `0` |
| LineHeight | `[String,Number]` | `0` |
| LineStackingStrategy | `String` | `'MaxHeight'` |
| TextIndent | `[String,Number]` | `0` |
| TextLineBounds | `String` | `'Full'` |
| OpticalMarginAlignment | `String` | `'None'` |
| IsColorFontEnabled | `[Boolean,String]` | `true` |
| IsTextScaleFactorEnabled | `[Boolean,String]` | `true` |
| TextReadingOrder | `String` | `'Default'` |
| FlowDirection | `String` | `'LeftToRight'` |
| TextDecorations | `String` | `'None'` |
| SelectionFlyout | `[String,Object]` | `null` |
| TextWrapping | `String` | `'Wrap'` |
| TextTrimming | `String` | `'None'` |
| MaxLines | `[String,Number]` | `0` |
| Width | `[String,Number]` | `''` |
| Height | `[String,Number]` | `''` |
| Margin | `[String,Number]` | `''` |
| Padding | `[String,Number]` | `''` |
| MinWidth | `[String,Number]` | `0` |
| MinHeight | `[String,Number]` | `0` |
| MaxWidth | `[String,Number]` | `''` |
| MaxHeight | `[String,Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String,Number]` | `1` |

声明事件为 `SelectionChanged`、`ContextMenuOpening`、`IsTextTrimmedChanged`。

公开成员为 `Element`、`TextHighlighters`、`HasOverflowContent`、`IsTextTrimmed`、`SelectedText`、`ContentStart`、`ContentEnd`、`SelectAll`、`Select`、`CopySelectionToClipboard`。

模板事件处理器包括 `contextmenu` → `onContextMenu`、`copy` → `onCopy`。

## RichTextBlockOverflow

源码 [src/components/RichTextBlockOverflow.vue](../src/components/RichTextBlockOverflow.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| OverflowContentTarget | `[String,Object]` | `null` |
| Margin | `[String,Number]` | `''` |
| Padding | `[String,Number]` | `''` |
| Width | `[String,Number]` | `''` |
| Height | `[String,Number]` | `''` |
| MinWidth | `[String,Number]` | `0` |
| MinHeight | `[String,Number]` | `0` |
| MaxWidth | `[String,Number]` | `''` |
| MaxHeight | `[String,Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String,Number]` | `1` |

声明事件为 无静态声明。

公开成员为 `Element`、`OverflowContentTarget`。

## RowDefinition

源码 [src/components/RowDefinition.vue](../src/components/RowDefinition.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Height | `[String, Number]` | `'*'` |
| MinHeight | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## ScrollBar

源码 [src/components/ScrollBar.vue](../src/components/ScrollBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Value | `number \| string` | `0` |
| Minimum | `number \| string` | `0` |
| Maximum | `number \| string` | `1` |
| ViewportSize | `number \| string` | `0` |
| SmallChange | `number \| string` | `1` |
| LargeChange | `number \| string` | `10` |
| Orientation | `string` | `'Vertical'` |
| IndicatorMode | `string` | `'None'` |
| IsEnabled | `boolean \| string` | `true` |
| Width | `number \| string` | 未显式声明 |
| Height | `number \| string` | 未显式声明 |
| Margin | `number \| string` | 未显式声明 |
| HorizontalAlignment | `string` | 未显式声明 |
| VerticalAlignment | `string` | 未显式声明 |

声明事件为 `Scroll`、`ValueChanged`。

公开成员为 `Value`、`Minimum`、`Maximum`、`ViewportSize`、`Orientation`。

模板事件处理器包括 `focus` → `soundFocus`、`pointerdown` → `startTouch`、`pointerenter` → `enter`、`pointermove` → `activity`、`pointerleave` → `leave`、`wheel` → `wheel`、`pointerdown` → `startTrack`、`pointerdown` → `startArrow(-1, $event)`、`pointerdown` → `startDrag`、`pointerdown` → `startArrow(1, $event)`。

## ScrollView

源码 [src/components/ScrollView.vue](../src/components/ScrollView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `unknown` | 未显式声明 |
| ContentOrientation | `string` | `'Vertical'` |
| HorizontalScrollBarVisibility | `string` | `'Auto'` |
| VerticalScrollBarVisibility | `string` | `'Auto'` |
| HorizontalScrollChainMode | `string` | `'Auto'` |
| VerticalScrollChainMode | `string` | `'Auto'` |
| ZoomChainMode | `string` | `'Auto'` |
| HorizontalScrollRailMode | `string` | `'Enabled'` |
| VerticalScrollRailMode | `string` | `'Enabled'` |
| HorizontalScrollMode | `string` | `'Auto'` |
| VerticalScrollMode | `string` | `'Auto'` |
| ZoomMode | `string` | `'Disabled'` |
| IgnoredInputKinds | `string \| number` | `'None'` |
| MinZoomFactor | `number \| string` | `0.1` |
| MaxZoomFactor | `number \| string` | `10` |
| HorizontalAnchorRatio | `number \| string` | `0` |
| VerticalAnchorRatio | `number \| string` | `0` |
| IsTabStop | `boolean \| string` | `false` |
| IsEnabled | `boolean \| string` | `true` |
| Width | `number \| string` | `''` |
| Height | `number \| string` | `''` |
| MinWidth | `number \| string` | `0` |
| MinHeight | `number \| string` | `0` |
| MaxWidth | `number \| string` | `''` |
| MaxHeight | `number \| string` | `''` |
| HorizontalAlignment | `string` | `'Stretch'` |
| VerticalAlignment | `string` | `'Stretch'` |
| Background | `string \| object` | `'Transparent'` |
| BorderBrush | `string` | `''` |
| BorderThickness | `number \| string` | `0` |
| CornerRadius | `number \| string` | `'{ThemeResource ControlCornerRadius}'` |
| Padding | `number \| string` | `0` |
| Margin | `number \| string` | `0` |

声明事件为 `ExtentChanged`、`StateChanged`、`ViewChanged`、`ScrollAnimationStarting`、`ZoomAnimationStarting`、`ScrollCompleted`、`ZoomCompleted`、`ScrollStarting`、`ZoomStarting`、`AnchorRequested`、`BringingIntoView`、`Loaded`。

公开成员为 `ScrollTo`、`ScrollBy`、`ZoomTo`、`ZoomBy`、`AddScrollVelocity`、`AddZoomVelocity`、`RegisterAnchorCandidate`、`UnregisterAnchorCandidate`、`CurrentAnchor`、`State`、`ZoomFactor`、`HorizontalOffset`、`VerticalOffset`、`ExtentWidth`、`ExtentHeight`、`ViewportWidth`、`ViewportHeight`、`ScrollableWidth`、`ScrollableHeight`、`ComputedHorizontalScrollMode`、`ComputedVerticalScrollMode`、`ComputedHorizontalScrollBarVisibility`、`ComputedVerticalScrollBarVisibility`、`ScrollPresenter`、`ExpressionAnimationSources`。

## ScrollViewer

源码 [src/components/ScrollViewer.vue](../src/components/ScrollViewer.vue)。

声明事件为 `ViewChanged`、`ViewChanging`、`DirectManipulationStarted`、`DirectManipulationCompleted`、`Loaded`。

公开成员为 `ChangeView`、`ZoomToFactor`、`scrollViewerRef`。

模板事件处理器包括 `pointerenter` → `handleViewerPointerEnter`、`pointermove` → `handleViewerPointerMove`、`pointerleave` → `handleViewerPointerLeave`、`scroll` → `handleScroll`、`wheel` → `handleWheel`、`keydown` → `handleKeyDown`、`touchstart` → `handleTouchStart`、`touchmove` → `handleTouchMove`、`touchend` → `handleTouchEnd`、`touchcancel` → `handleTouchEnd`。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## SelectorBar

源码 [src/components/SelectorBar.vue](../src/components/SelectorBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Style | `[String, Object]` | `null` |
| Items | `[Array, String]` | `undefined` |
| SelectedItem | `null` | `undefined` |
| Padding | `[String, Number]` | `'{ThemeResource SelectorBarPadding}'` |
| Background | `String` | `'Transparent'` |
| BorderBrush | `String` | `'Transparent'` |
| CornerRadius | `[String, Number]` | `0` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Top'` |
| TabNavigation | `String` | `'Once'` |
| IsTabStop | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| FlowDirection | `String` | `'LeftToRight'` |

声明事件为 `SelectionChanged`、`update:SelectedItem`。

公开成员为 `Style`、`Items`、`SelectedItem`、`IsEnabled`、`FlowDirection`。

模板事件处理器包括 `focusin` → `soundFocus($event); onGotFocus($event)`。

## SelectorBarItem

源码 [src/components/SelectorBarItem.vue](../src/components/SelectorBarItem.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Style | `[String, Object]` | `null` |
| Text | `[String, Number]` | `''` |
| Tag | `[String, Number]` | `''` |
| Icon | `[String, Object]` | `null` |
| Child | `null` | `null` |
| IsSelected | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| IsHitTestVisible | `[Boolean, String]` | `true` |
| Visibility | `String` | `'Visible'` |
| Padding | `[String, Number]` | `'12,10,12,7'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| Opacity | `[String, Number]` | `1` |
| BackgroundSizing | `String` | `'OuterBorderEdge'` |
| Background | `String` | `'Transparent'` |
| Foreground | `String` | `'{ThemeResource SelectorBarItemForeground}'` |
| BorderBrush | `String` | `'{ThemeResource SelectorBarItemBorderBrush}'` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| HorizontalContentAlignment | `String` | `'Left'` |
| VerticalContentAlignment | `String` | `'Top'` |
| FontFamily | `String` | `'{ThemeResource ContentControlThemeFontFamily}'` |
| FontSize | `[String, Number]` | `14` |
| FontWeight | `String` | `'Normal'` |
| FocusVisualMargin | `[String, Number]` | `-2` |
| UseSystemFocusVisuals | `[Boolean, String]` | `true` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `pointerenter` → `onPointerEnter`、`pointerleave` → `onPointerLeave`、`pointerdown` → `onPointerDown`、`pointerup` → `onPointerUp`、`pointercancel` → `cancelPointer`、`lostpointercapture` → `cancelPointer`、`click` → `onClick`、`keydown` → `onKeyDown`、`focus` → `onFocus`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## SemanticZoom

源码 [src/components/SemanticZoom.vue](../src/components/SemanticZoom.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ZoomedInView | `Object` | `null` |
| ZoomedOutView | `Object` | `null` |
| IsZoomedInViewActive | `[Boolean, String]` | `true` |
| CanChangeViews | `[Boolean, String]` | `true` |
| IsZoomOutButtonEnabled | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| TabNavigation | `String` | `'Once'` |
| Width | `[Number, String]` | `''` |
| Height | `[Number, String]` | `''` |
| MinWidth | `[Number, String]` | `''` |
| MaxWidth | `[Number, String]` | `''` |
| MinHeight | `[Number, String]` | `''` |
| MaxHeight | `[Number, String]` | `''` |
| Margin | `[Number, String]` | `0` |
| Padding | `[Number, String]` | `0` |
| Background | `String` | `'Transparent'` |
| BorderBrush | `String` | `'Transparent'` |
| BorderThickness | `[Number, String]` | `0` |
| ScrollViewer.HorizontalScrollMode | `String` | `'Disabled'` |
| ScrollViewer.VerticalScrollMode | `String` | `'Disabled'` |
| ScrollViewer.IsHorizontalRailEnabled | `[Boolean, String]` | `false` |
| ScrollViewer.IsVerticalRailEnabled | `[Boolean, String]` | `false` |
| ScrollViewer.ZoomMode | `String` | `'Disabled'` |

声明事件为 `update:IsZoomedInViewActive`、`ViewChangeStarted`、`ViewChangeCompleted`。

公开成员为 `ToggleActiveView`、`StartBringIntoView`、`IsZoomedInViewActive`、`ZoomedInView`、`ZoomedOutView`。

模板事件处理器包括 `keydown` → `onKeyDown`、`wheel` → `onWheel`、`semanticzoomrequest` → `onSemanticZoomRequest`、`touchstart` → `onLegacyTouch`、`touchmove` → `onLegacyTouch`、`touchend` → `onLegacyTouch`、`touchcancel` → `onLegacyTouch`、`pointerdown` → `onPointerDown`、`pointermove` → `onPointerMove`、`pointerup` → `onPointerEnd`、`pointercancel` → `onPointerEnd`、`lostpointercapture` → `onPointerEnd`。

## SettingsCard

源码 [src/components/SettingsCard.vue](../src/components/SettingsCard.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Header | `[String, Number]` | `''` |
| Description | `[String, Number]` | `''` |
| HeaderIcon | `String` | `''` |
| ActionIcon | `String` | `'\uE974'` |
| ActionIconToolTip | `String` | `''` |
| IsClickEnabled | `Boolean` | `false` |
| ContentAlignment | `String` | `'Right'` |
| IsActionIconVisible | `Boolean` | `true` |
| Height | `[String, Number]` | `''` |
| Width | `[String, Number]` | `''` |

声明事件为 `Click`。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `click` → `handleClick`。

## Slider

源码 [src/components/Slider.vue](../src/components/Slider.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Value | `[Number, String]` | `0` |
| Minimum | `[Number, String]` | `0` |
| Maximum | `[Number, String]` | `100` |
| SmallChange | `[Number, String]` | `1` |
| LargeChange | `[Number, String]` | `10` |
| StepFrequency | `[Number, String]` | `1` |
| Header | `[String, Number, Object]` | `''` |
| Orientation | `String` | `'Horizontal'` |
| IsDirectionReversed | `[Boolean, String]` | `false` |
| TickFrequency | `[Number, String]` | `0` |
| TickPlacement | `String` | `'None'` |
| SnapsTo | `String` | `'StepValues'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsThumbToolTipEnabled | `[Boolean, String]` | `true` |
| ThumbToolTipValueConverter | `[String, Function, Object]` | `null` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| Padding | `[String, Number]` | `0` |
| CornerRadius | `[String, Number]` | `'{ThemeResource SliderTrackCornerRadius}'` |
| Background | `[String, Object]` | `'{ThemeResource SliderTrackFill}'` |
| Foreground | `[String, Object]` | `'{ThemeResource SliderTrackValueFill}'` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| FlowDirection | `String` | `''` |
| RequestedTheme | `String` | `'Default'` |
| Visibility | `String` | `'Visible'` |
| IsHitTestVisible | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| TabIndex | `[Number, String]` | `0` |
| IsFocusEngagementEnabled | `[Boolean, String]` | `true` |

声明事件为 `update:Value`、`update:SnapsTo`、`update:Minimum`、`update:Maximum`、`update:SmallChange`、`update:LargeChange`、`update:StepFrequency`、`update:TickFrequency`、`update:IsEnabled`、`update:IsThumbToolTipEnabled`、`update:Orientation`、`update:IsDirectionReversed`、`update:TickPlacement`、`update:Header`、`update:Width`、`update:Height`、`ValueChanged`。

公开成员为 `Value`、`SnapsTo`、`IntermediateValue`、`IsDragging`、`Element`、`Focus`。

模板事件处理器包括 `focus` → `soundFocus`、`keydown` → `onKeyDown`、`focus` → `onFocus`、`blur` → `onBlur`、`pointerdown` → `onPointerDown`、`pointerenter` → `onPointerEnter`、`pointerleave` → `onPointerLeave`、`lostpointercapture` → `onPointerCaptureLost`、`pointerdown` → `onThumbPointerDown`、`pointerenter` → `onThumbPointerEnter`、`pointerleave` → `onThumbPointerLeave`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## SplitButton

源码 [src/components/SplitButton.vue](../src/components/SplitButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `''` |
| Flyout | `null` | `undefined` |
| ContentTemplate | `null` | `undefined` |
| ContentTransitions | `null` | `undefined` |
| Command | `[Object, String]` | `undefined` |
| CommandParameter | 未显式声明 | `undefined` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `true` |
| Background | `String` | `''` |
| Foreground | `String` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `1` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `'11,6,11,7'` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| HorizontalContentAlignment | `String` | `'Center'` |
| VerticalContentAlignment | `String` | `'Center'` |
| FontFamily | `String` | `'{ThemeResource ContentControlThemeFontFamily}'` |
| FontSize | `[String, Number]` | `14` |
| FontWeight | `String` | `'Normal'` |
| CornerRadius | `[String, Number]` | `4` |
| UseSystemFocusVisuals | `[Boolean, String]` | `true` |
| FocusVisualMargin | `[String, Number]` | `-1` |
| Visibility | `String` | `'Visible'` |
| RequestedTheme | `String` | `'Default'` |

声明事件为 `Click`。

公开成员为 `IsEnabled`、`RequestedTheme`、`ContentTemplate`、`ContentTransitions`、`Name`、`Content`、`Flyout`、`Command`、`CommandParameter`、`Element`、`IsFlyoutOpen`、`Focus`。

模板事件处理器包括 `focus` → `sound.focus`、`keydown` → `onKeyDown`、`keyup` → `onKeyUp`、`blur` → `clearKey`。

## SplitView

源码 [src/components/SplitView.vue](../src/components/SplitView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Pane | `[String, Number, Object]` | `''` |
| Content | `[String, Number, Object]` | `''` |
| IsPaneOpen | `[Boolean, String]` | `false` |
| DisplayMode | `String` | `'Overlay'` |
| PanePlacement | `String` | `'Left'` |
| OpenPaneLength | `[String, Number]` | `'{ThemeResource SplitViewOpenPaneThemeLength}'` |
| CompactPaneLength | `[String, Number]` | `'{ThemeResource SplitViewCompactPaneThemeLength}'` |
| PaneBackground | `[String, Object]` | `'{ThemeResource SystemControlPageBackgroundChromeLowBrush}'` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| Background | `[String, Object]` | `''` |
| Foreground | `[String, Object]` | `''` |
| BorderBrush | `[String, Object]` | `'{ThemeResource SystemControlForegroundTransparentBrush}'` |
| BorderThickness | `[String, Number]` | `'0,0,1,0'` |
| CornerRadius | `[String, Number]` | `'{ThemeResource SplitViewPaneRootCornerRadius}'` |
| Padding | `[String, Number]` | `0` |
| HorizontalContentAlignment | `String` | `'Stretch'` |
| VerticalContentAlignment | `String` | `'Stretch'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| IsTabStop | `[Boolean, String]` | `true` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsHitTestVisible | `[Boolean, String]` | `true` |
| Opacity | `[String, Number]` | `1` |
| Visibility | `String` | `'Visible'` |

声明事件为 `update:IsPaneOpen`、`update:DisplayMode`、`update:PanePlacement`、`update:OpenPaneLength`、`update:CompactPaneLength`、`update:PaneBackground`、`update:Background`、`update:LightDismissOverlayMode`、`PaneOpening`、`PaneOpened`、`PaneClosing`、`PaneClosed`。

公开成员为 `IsPaneOpen`、`DisplayMode`、`PanePlacement`、`OpenPaneLength`、`CompactPaneLength`、`PaneBackground`、`Background`、`LightDismissOverlayMode`、`TemplateSettings`。

模板事件处理器包括 `keydown` → `onKeyDown`、`pointerdown` → `blockDismissPointer`、`pointerup` → `onLightDismissReleased`。

## StackPanel

源码 [src/components/StackPanel.vue](../src/components/StackPanel.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Orientation | `String` | `'Vertical'` |
| Spacing | `[String, Number]` | `0` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| BackgroundSizing | `String` | `''` |
| BorderBrush | `String` | `''` |
| BorderThickness | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `update:Orientation`、`update:Spacing`。

公开成员为 `Orientation`、`Spacing`。

## SvgImageSource

源码 [src/components/SvgImageSource.vue](../src/components/SvgImageSource.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| UriSource | `[String, Object]` | `''` |
| RasterizePixelWidth | `[Number, String]` | `0` |
| RasterizePixelHeight | `[Number, String]` | `0` |

声明事件为 `Opened`、`OpenFailed`。

公开成员为 无可静态解析的公开成员。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## SwipeControl

源码 [src/components/SwipeControl.vue](../src/components/SwipeControl.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| LeftItems | `[Object, String]` | `undefined` |
| RightItems | `[Object, String]` | `undefined` |
| TopItems | `[Object, String]` | `undefined` |
| BottomItems | `[Object, String]` | `undefined` |
| Content | 未显式声明 | `undefined` |
| ContentTemplate | 未显式声明 | `undefined` |
| DataContext | 未显式声明 | `undefined` |
| Background | `[Object, String]` | `'Transparent'` |
| BorderBrush | `[Object, String]` | `'Transparent'` |
| BorderThickness | `[Number, String]` | `0` |
| CornerRadius | `[Number, String]` | `0` |
| Padding | `[Number, String]` | `0` |
| Margin | `[Number, String]` | `0` |
| Width | `[Number, String]` | `''` |
| Height | `[Number, String]` | `''` |
| MinWidth | `[Number, String]` | `88` |
| MinHeight | `[Number, String]` | `40` |
| MaxWidth | `[Number, String]` | `''` |
| MaxHeight | `[Number, String]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| IsEnabled | `[Boolean, String]` | `true` |
| IsTabStop | `[Boolean, String]` | `false` |
| Visibility | `String` | `'Visible'` |
| AutomationProperties.Name | `String` | `''` |

声明事件为 `PointerEntered`、`PointerExited`、`ContextRequested`。

公开成员为 `Close`、`Content`、`ContentTemplate`、`DataContext`、`Element`。

模板事件处理器包括 `focus` → `soundFocus`、`pointerdown` → `pointerDown`、`pointermove` → `pointerMove`、`pointerup` → `pointerUp`、`pointercancel` → `pointerCancel`、`lostpointercapture` → `captureLost`、`click` → `suppressClick`、`contextmenu` → `contextRequested`、`pointerenter` → `emit('PointerEntered', exposed, $event)`、`pointerleave` → `emit('PointerExited', exposed, $event)`、`pointerdown` → `itemPointerDown`、`pointermove` → `itemPointerMove`、`pointerup` → `itemPointerUp`、`pointercancel` → `itemPointerCancel`、`lostpointercapture` → `itemPointerCaptureLost`、`click` → `itemClicked(item, $event)`、`click` → `dismiss`。

## SwitchPresenter

源码 [src/components/SwitchPresenter.vue](../src/components/SwitchPresenter.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Value | `[String, Number, Boolean, Object]` | `null` |
| SwitchCases | `Array` | `() => []` |
| TargetType | `[String, Object, Function]` | `null` |

声明事件为 无静态声明。

公开成员为 `Value`、`SwitchCases`、`CurrentCase`、`TargetType`。

## SymbolIcon

源码 [src/components/SymbolIcon.vue](../src/components/SymbolIcon.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Symbol | `[String, Number]` | `'Emoji'` |

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

有 2 处宏表达式需要进一步解析，详见 source-contracts.json。

## SystemBackdropElement

源码 [src/components/SystemBackdropElement.vue](../src/components/SystemBackdropElement.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| SystemBackdrop | `[String, Object]` | `undefined` |
| CornerRadius | `[String, Number]` | `0` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `0` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String, Number]` | `1` |
| RequestedTheme | `String` | `'Default'` |
| IsHitTestVisible | `[Boolean, String]` | `true` |

声明事件为 `update:SystemBackdrop`、`update:CornerRadius`。

公开成员为 `SystemBackdrop`、`CornerRadius`、`Element`、`State`。

## TabView

源码 [src/components/TabView.vue](../src/components/TabView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| TabWidthMode | `null as unknown as PropType<unknown>` | `'Equal' as unknown` |
| CloseButtonOverlayMode | `null as unknown as PropType<unknown>` | `'Auto' as unknown` |
| TabStripHeader | `null as unknown as PropType<unknown>` | `null as unknown` |
| TabStripHeaderTemplate | `null as unknown as PropType<unknown>` | `null as unknown` |
| TabStripFooter | `null as unknown as PropType<unknown>` | `null as unknown` |
| TabStripFooterTemplate | `null as unknown as PropType<unknown>` | `null as unknown` |
| IsAddTabButtonVisible | `null as unknown as PropType<unknown>` | `true as unknown` |
| AddTabButtonCommand | `null as unknown as PropType<unknown>` | `null as unknown` |
| AddTabButtonCommandParameter | `null as unknown as PropType<unknown>` | `null as unknown` |
| TabItemsSource | `null as unknown as PropType<unknown>` | `null as unknown` |
| TabItemTemplate | `null as unknown as PropType<unknown>` | `null as unknown` |
| TabItemTemplateSelector | `null as unknown as PropType<unknown>` | `null as unknown` |
| CanDragTabs | `null as unknown as PropType<unknown>` | `false as unknown` |
| CanReorderTabs | `null as unknown as PropType<unknown>` | `true as unknown` |
| AllowDropTabs | `null as unknown as PropType<unknown>` | `true as unknown` |
| CanTearOutTabs | `null as unknown as PropType<unknown>` | `false as unknown` |
| SelectedIndex | `null as unknown as PropType<unknown>` | `0 as unknown` |
| SelectedItem | `null as unknown as PropType<unknown>` | `undefined as unknown` |
| IsEnabled | `null as unknown as PropType<unknown>` | `true as unknown` |
| IsTabStop | `null as unknown as PropType<unknown>` | `false as unknown` |
| Visibility | `null as unknown as PropType<unknown>` | `'Visible' as unknown` |
| Background | `null as unknown as PropType<unknown>` | `'{ThemeResource TabViewBackground}' as unknown` |
| Foreground | `null as unknown as PropType<unknown>` | `'' as unknown` |
| BorderBrush | `null as unknown as PropType<unknown>` | `'' as unknown` |
| BorderThickness | `null as unknown as PropType<unknown>` | `0 as unknown` |
| CornerRadius | `null as unknown as PropType<unknown>` | `0 as unknown` |
| Margin | `null as unknown as PropType<unknown>` | `0 as unknown` |
| Padding | `null as unknown as PropType<unknown>` | `'{ThemeResource TabViewHeaderPadding}' as unknown` |
| Width | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Height | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MinWidth | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MinHeight | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MaxWidth | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MaxHeight | `null as unknown as PropType<unknown>` | `'' as unknown` |
| HorizontalAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| VerticalAlignment | `null as unknown as PropType<unknown>` | `'Top' as unknown` |
| RequestedTheme | `null as unknown as PropType<unknown>` | `'Default' as unknown` |
| FlowDirection | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Opacity | `null as unknown as PropType<unknown>` | `1 as unknown` |
| IsHitTestVisible | `null as unknown as PropType<unknown>` | `true as unknown` |

声明事件为 `Loaded`、`SelectionChanged`、`TabCloseRequested`、`TabDroppedOutside`、`AddTabButtonClick`、`TabItemsChanged`、`TabDragStarting`、`TabDragCompleted`、`TabStripDragOver`、`TabStripDrop`、`TabTearOutWindowRequested`、`TabTearOutRequested`、`ExternalTornOutTabsDropping`、`ExternalTornOutTabsDropped`、`update:SelectedIndex`、`update:SelectedItem`。

公开成员为 `Element`、`TabItems`、`SelectedIndex`、`SelectedItem`、`ContainerFromIndex`、`ContainerFromItem`、`IndexFromContainer`、`Focus`、`RequestTearOut`、`ActualWidth`、`ActualHeight`。

模板事件处理器包括 `keydown` → `keyDown`、`pointerenter` → `stripHovered = isHoverPointer($event)`、`pointerleave` → `leaveStrip`、`lostpointercapture` → `pendingPointer = null`、`dragenter` → `nativeDragOver`、`dragover` → `nativeDragOver`、`drop` → `nativeDrop`、`dragleave` → `nativeDragLeave`、`wheel` → `stripWheel`、`pointerdown` → `beginScrollRepeat($event, -1)`、`pointerup` → `endScrollRepeat`、`pointercancel` → `endScrollRepeat`、`lostpointercapture` → `endScrollRepeat`、`click` → `scrollClick(-1)`、`scroll` → `updateScroll`、`pointerdown` → `beginScrollRepeat($event, 1)`、`click` → `scrollClick(1)`、`focus` → `sound.focus`、`click` → `add`。

## TabViewItem

源码 [src/components/TabViewItem.vue](../src/components/TabViewItem.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Header | `null as unknown as PropType<unknown>` | `null as unknown` |
| HeaderTemplate | `null as unknown as PropType<unknown>` | `null as unknown` |
| IconSource | `null as unknown as PropType<unknown>` | `null as unknown` |
| Content | `null as unknown as PropType<unknown>` | `null as unknown` |
| ContentTemplate | `null as unknown as PropType<unknown>` | `null as unknown` |
| IsClosable | `null as unknown as PropType<unknown>` | `true as unknown` |
| IsEnabled | `null as unknown as PropType<unknown>` | `true as unknown` |
| IsSelected | `null as unknown as PropType<unknown>` | `false as unknown` |
| IsTabStop | `null as unknown as PropType<unknown>` | `true as unknown` |
| Visibility | `null as unknown as PropType<unknown>` | `'Visible' as unknown` |
| Background | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Foreground | `null as unknown as PropType<unknown>` | `'' as unknown` |
| BorderBrush | `null as unknown as PropType<unknown>` | `'' as unknown` |
| BorderThickness | `null as unknown as PropType<unknown>` | `1 as unknown` |
| CornerRadius | `null as unknown as PropType<unknown>` | `'{ThemeResource OverlayCornerRadius}' as unknown` |
| Width | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Height | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MinWidth | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MaxWidth | `null as unknown as PropType<unknown>` | `'' as unknown` |
| MinHeight | `null as unknown as PropType<unknown>` | `32 as unknown` |
| MaxHeight | `null as unknown as PropType<unknown>` | `'' as unknown` |
| Margin | `null as unknown as PropType<unknown>` | `0 as unknown` |
| Padding | `null as unknown as PropType<unknown>` | `'' as unknown` |
| HorizontalAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| VerticalAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| HorizontalContentAlignment | `null as unknown as PropType<unknown>` | `'Stretch' as unknown` |
| VerticalContentAlignment | `null as unknown as PropType<unknown>` | `'Center' as unknown` |
| FontSize | `null as unknown as PropType<unknown>` | `12 as unknown` |
| FontWeight | `null as unknown as PropType<unknown>` | `'Normal' as unknown` |
| Opacity | `null as unknown as PropType<unknown>` | `1 as unknown` |
| ContextFlyout | `null as unknown as PropType<unknown>` | `null as unknown` |
| AccessKey | `null as unknown as PropType<unknown>` | `'' as unknown` |
| DataContext | `null as unknown as PropType<unknown>` | `null as unknown` |

声明事件为 `CloseRequested`、`update:IsSelected`。

公开成员为 `tabViewItemIdentityKey`、`Element`、`$el`、`ParentTabView`、`TabView`、`IsSelected`、`Content`、`ContentTemplate`、`ActualWidth`、`ActualHeight`、`TabViewTemplateSettings`、`Focus`、`RequestClose`、`RaiseCloseRequested`。

模板事件处理器包括 `click` → `select`、`keydown` → `keyDown`、`focus` → `sound.focus($event); owner?.SetFocused(key())`、`contextmenu` → `contextMenu`、`pointerenter` → `hovered = isHoverPointer($event)`、`pointerleave` → `hovered = false; pressed = false`、`pointerdown` → `pointerDown`、`pointerup` → `pointerUp`、`pointercancel` → `pressed = false`、`lostpointercapture` → `pressed = false`、`auxclick` → ``、`dragstart` → `owner?.DragStart($event, key())`、`dragend` → `owner?.DragEnd($event)`、`pointerdown` → ``、`click` → `closeByButton`。

## TableView

源码 [src/components/TableView.vue](../src/components/TableView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `readonly TableItem[] \| Pick<TableViewSource, "view">` | 未显式声明 |
| Columns | `readonly TableColumn[]` | 未显式声明 |
| UseLayoutRounding | `boolean \| string` | `true` |
| Height | `number` | `280` |
| MaxWidth | `number` | 未显式声明 |
| RowBackground | `string` | 未显式声明 |
| IsReadOnly | `boolean` | `true` |
| CanUserResizeColumns | `boolean` | `true` |
| CanUserSortColumns | `boolean` | `true` |
| SelectionMode | `'Single' \| 'None'` | `'Single'` |
| Density | `'Compact' \| 'Standard' \| 'Comfortable'` | `'Standard'` |
| GridLinesVisibility | `'All' \| 'Horizontal' \| 'Vertical' \| 'None'` | `'All'` |
| AlternatingRowBackground | `string` | 未显式声明 |

声明事件为 `SelectionChanged`、`Sorted`、`BeginningEdit`、`CellEditEnding`。

公开成员为 `ExpandAllRows`、`CollapseAllRows`、`ExpandAllGroups`、`CollapseAllGroups`、`SortByColumn`、`Columns`、`IsEditing`、`SelectedItem`。

模板事件处理器包括 `ViewChanged` → `updateOffsets`、`focus` → `soundFocus`、`keydown` → `sort(column,i)`、`click` → `sort(column,i)`、`pointerdown` → `resize($event,column,i)`、`click` → ``、`keydown` → `onRowKey($event,item)`、`click` → `toggleGroup(group.key)`、`keydown` → `toggleGroup(group.key)`、`click` → `select(item)`、`keydown` → `edit(item,column)`、`dblclick` → `edit(item,column)`、`mousedown` → ``、`click` → `expand(item,!isOpen(item))`、`keydown` → `!$event.isComposing && end(true)`、`keydown` → `end(false)`、`focusout` → `end(true)`。

## TeachingTip

源码 [src/components/TeachingTip.vue](../src/components/TeachingTip.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsOpen | `[Boolean, String]` | `undefined` |
| Target | `[Object, String]` | `null` |
| Title | `String` | `''` |
| Subtitle | `String` | `''` |
| Content | `[String, Number, Object]` | `null` |
| HeroContent | `[String, Number, Object]` | `null` |
| ActionButtonContent | `[String, Number, Object]` | `null` |
| CloseButtonContent | `[String, Number, Object]` | `null` |
| ActionButtonStyle | `[String, Object]` | `'{ThemeResource DefaultButtonStyle}'` |
| CloseButtonStyle | `[String, Object]` | `'{ThemeResource DefaultButtonStyle}'` |
| ActionButtonCommand | `[Function, Object, String]` | `null` |
| ActionButtonCommandParameter | 未显式声明 | `null` |
| CloseButtonCommand | `[Function, Object, String]` | `null` |
| CloseButtonCommandParameter | 未显式声明 | `null` |
| IconSource | `[String, Object]` | `null` |
| TailVisibility | `String` | `'Auto'` |
| PreferredPlacement | `String` | `'Auto'` |
| PlacementMargin | `[String, Number, Object]` | `0` |
| ShouldConstrainToRootBounds | `[Boolean, String]` | `true` |
| IsLightDismissEnabled | `[Boolean, String]` | `false` |
| HeroContentPlacement | `String` | `'Auto'` |
| RequestedTheme | `String` | `'Default'` |
| Width | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| Background | `[String, Object]` | `'{ThemeResource TeachingTipBackgroundBrush}'` |
| Foreground | `String` | `'{ThemeResource TeachingTipForegroundBrush}'` |
| BorderBrush | `String` | `'{ThemeResource TeachingTipBorderBrush}'` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `'{ThemeResource OverlayCornerRadius}'` |

声明事件为 `update:IsOpen`、`ActionButtonClick`、`CloseButtonClick`、`Closing`、`Closed`、`Opened`。

公开成员为 `IsOpen`、`Target`、`Title`、`Subtitle`、`Element`、`TemplateSettings`。

模板事件处理器包括 `pointerdown` → `OnLightDismissPointerDown`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## TextBlock

源码 [src/components/TextBlock.vue](../src/components/TextBlock.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Text | `[String, Number]` | `''` |
| Style | `String` | `''` |
| CharacterSpacing | `[String, Number]` | `''` |
| FontFamily | `String` | `''` |
| FontSize | `[String, Number]` | `''` |
| FontStretch | `String` | `''` |
| FontStyle | `String` | `''` |
| FontWeight | `[String, Number]` | `''` |
| Foreground | `[String,Object]` | `''` |
| HorizontalTextAlignment | `String` | `''` |
| IsColorFontEnabled | `Boolean` | `true` |
| IsTextSelectionEnabled | `[Boolean, String]` | `false` |
| IsTextScaleFactorEnabled | `[Boolean, String]` | `true` |
| LineHeight | `[String, Number]` | `''` |
| LineStackingStrategy | `String` | `''` |
| Margin | `String` | `''` |
| MaxLines | `[String, Number]` | `''` |
| OpticalMarginAlignment | `String` | `''` |
| Padding | `String` | `''` |
| SelectionFlyout | `[String, Object]` | `''` |
| SelectionHighlightColor | `[String,Object]` | `''` |
| TextAlignment | `String` | `''` |
| TextDecorations | `String` | `''` |
| TextLineBounds | `String` | `''` |
| TextReadingOrder | `String` | `''` |
| TextTrimming | `String` | `''` |
| TextWrapping | `String` | `''` |
| FlowDirection | `String` | `'LeftToRight'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |
| Visibility | `String` | `'Visible'` |
| Opacity | `[String, Number]` | `''` |

声明事件为 `SelectionChanged`、`ContextMenuOpening`、`IsTextTrimmedChanged`、`update:Foreground`。

公开成员为 `Foreground`、`Element`、`SelectedText`、`IsTextTrimmed`、`ContentStart`、`ContentEnd`、`SelectAll`、`Select`、`CopySelectionToClipboard`、`TextHighlighters`。

模板事件处理器包括 `mousedown` → `preserveRightClickSelection`、`contextmenu` → `onContextMenu`、`copy` → `onCopyingToClipboard`。

## TextBox

源码 [src/components/TextBox.vue](../src/components/TextBox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Text | `string` | 未显式声明 |
| PlaceholderText | `string` | `''` |
| Header | `unknown` | `() => ''` |
| HeaderTemplate | `unknown` | 未显式声明 |
| ContextFlyout | `unknown` | 未显式声明 |
| SelectionFlyout | `unknown` | 未显式声明 |
| Description | `string` | `''` |
| AcceptsReturn | `boolean \| string` | `false` |
| IsReadOnly | `boolean \| string` | `false` |
| IsEnabled | `boolean \| string` | `true` |
| ShowDeleteButton | `boolean \| string` | `true` |
| MaxLength | `number \| string` | `0` |
| TextWrapping | `TextWrapping \| XamlExpression` | `'NoWrap'` |
| TextAlignment | `TextAlignment \| XamlExpression` | `'Left'` |
| IsSpellCheckEnabled | `boolean \| string` | `true` |
| IsTextPredictionEnabled | `boolean \| string` | `true` |
| InputScope | `string` | `'Default'` |
| CharacterCasing | `CharacterCasing \| XamlExpression` | `'Normal'` |
| SelectionHighlightColor | `string` | `''` |
| DesiredCandidateWindowAlignment | `CandidateWindowAlignment \| XamlExpression` | `'Default'` |
| IsColorFontEnabled | `boolean \| string` | `true` |
| PreventKeyboardDisplayOnProgrammaticFocus | `boolean \| string` | `false` |
| FontFamily | `string` | `''` |
| FontSize | `number \| string` | `''` |
| FontStyle | `string` | `'Normal'` |
| FontWeight | `number \| string` | `''` |
| Foreground | `string` | `''` |
| Background | `string` | `''` |
| BorderBrush | `string` | `''` |
| BorderThickness | `number \| string` | `1` |
| Padding | `number \| string` | `''` |
| CornerRadius | `number \| string` | `4` |
| PlaceholderForeground | `string` | `''` |
| CharacterSpacing | `number \| string` | `0` |
| Width | `number \| string` | `''` |
| Height | `number \| string` | `''` |
| Margin | `number \| string` | `''` |
| HorizontalAlignment | `string` | `''` |
| VerticalAlignment | `string` | `''` |
| MinWidth | `number \| string` | `''` |
| MaxWidth | `number \| string` | `''` |
| MinHeight | `number \| string` | `''` |
| MaxHeight | `number \| string` | `''` |

声明事件为 `update:Text`、`BeforeTextChanging`、`TextChanging`、`TextChanged`、`SelectionChanged`、`SelectionChanging`、`GotFocus`、`LostFocus`、`KeyDown`、`Paste`、`CuttingToClipboard`、`CopyingToClipboard`、`ContextMenuOpening`、`CandidateWindowBoundsChanged`、`TextCompositionStarted`、`TextCompositionChanged`、`TextCompositionEnded`。

公开成员为 `Element`、`IsEnabled`、`IsReadOnly`、`AcceptsReturn`、`TextWrapping`、`Text`、`Focus`、`ContextFlyout`、`SelectionFlyout`、`SelectAll`、`Select`、`GetRectFromCharacterIndex`、`Undo`、`Redo`、`CopySelectionToClipboard`、`CutSelectionToClipboard`、`PasteFromClipboard`、`CanUndo`、`CanRedo`、`SelectedText`、`SelectionStart`、`SelectionLength`。

模板事件处理器包括 `pointerenter` → `onPointerEnter`、`pointerleave` → `onPointerLeave`、`input` → `onInput`、`focus` → `sound.focus($event); onFocus()`、`blur` → `onBlur`、`keydown` → `onKeydown`、`keyup` → `onKeyup`、`paste` → `onPaste`、`mousedown` → `preserveRightClickSelection`、`contextmenu` → `onContextMenu`、`select` → `onSelect`、`pointerup` → `onSelectionPointerUp`、`cut` → `onCuttingToClipboard`、`copy` → `onCopyingToClipboard`、`compositionstart` → `onCompositionStart`、`compositionupdate` → `onCompositionChanged`、`compositionend` → `onCompositionEnd`、`pointerdown` → `imePreview = undefined`、`pointerdown` → ``、`click` → `clearText`。

## ThemeShadow

源码 [src/components/ThemeShadow.vue](../src/components/ThemeShadow.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## TimePicker

源码 [src/components/TimePicker.vue](../src/components/TimePicker.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ClockIdentifier | `String` | `undefined` |
| Header | `null` | `null` |
| HeaderTemplate | `null` | `null` |
| HeaderPlacement | `String` | `'Top'` |
| IsEnabled | `[Boolean, String]` | `true` |
| Language | `String` | `''` |
| LightDismissOverlayMode | `String` | `'Auto'` |
| MinuteIncrement | `[Number, String]` | `1` |
| SelectedTime | `[Number, String]` | `undefined` |
| Time | `[Number, String]` | `undefined` |
| RequestedTheme | `String` | `'Default'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Padding | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Left'` |
| VerticalAlignment | `String` | `'Center'` |
| Visibility | `String` | `'Visible'` |
| FontSize | `[String, Number]` | `''` |
| FontFamily | `String` | `''` |
| FontWeight | `[String, Number]` | `'Normal'` |
| Background | `String` | `'{ThemeResource TimePickerButtonBackground}'` |
| Foreground | `String` | `'{ThemeResource TimePickerButtonForeground}'` |
| BorderBrush | `String` | `'{ThemeResource TimePickerButtonBorderBrush}'` |
| BorderThickness | `[String, Number]` | `1` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |

声明事件为 `TimeChanged`、`SelectedTimeChanged`、`update:Time`、`update:SelectedTime`。

公开成员为 `Time`、`SelectedTime`、`Focus`。

## TitleBar

源码 [src/components/TitleBar.vue](../src/components/TitleBar.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Title | `String` | `''` |
| Subtitle | `String` | `''` |
| IconSource | `[String, Object]` | `null` |
| IsBackButtonVisible | `[Boolean, String]` | `false` |
| IsBackButtonEnabled | `[Boolean, String]` | `true` |
| IsPaneToggleButtonVisible | `[Boolean, String]` | `false` |
| IsPaneOpen | `[Boolean, String]` | `true` |
| IsCaptionButtonsVisible | `[Boolean, String]` | `false` |
| CaptionButtonsFramework | `String` | `''` |
| LeftHeader | `null as unknown as PropType<unknown>` | `null` |
| Content | `null as unknown as PropType<unknown>` | `null` |
| RightHeader | `null as unknown as PropType<unknown>` | `null` |
| IsEnabled | `[Boolean, String]` | `true` |
| FlowDirection | `String` | `'LeftToRight'` |
| Visibility | `String` | `'Visible'` |
| AutoRefreshDragRegions | `[Boolean, String]` | `false` |
| PreferredHeightOption | `String` | `'Standard'` |
| Background | `String` | `''` |
| Foreground | `String` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `''` |
| VerticalAlignment | `String` | `''` |

声明事件为 `BackRequested`、`PaneToggleRequested`、`LayoutUpdated`、`CaptionButtonRequested`、`MinimizeRequested`、`MaximizeRequested`、`CloseRequested`。

公开成员为 `Element`、`isCompact`、`isNarrow`、`ResolvedHeightOption`、`TemplateSettings`、`ShowSystemMenu`、`RecomputeDragRegions`。

模板事件处理器包括 `click` → `requestSystemMenu`、`contextmenu` → `requestSystemMenu`、`keydown` → `requestSystemMenu`、`click` → `activateCaptionButton('minimize')`、`keydown` → `activateCaptionButton('minimize')`、`keydown` → ``、`keyup` → `activateCaptionButton('minimize')`、`pointerenter` → `setCaptionButtonPointer('minimize', 'pointerOver', $event)`、`pointerleave` → `setCaptionButtonPointer('minimize', 'normal', $event)`、`pointerdown` → `setCaptionButtonPointer('minimize', 'pressed', $event)`、`pointerup` → `setCaptionButtonPointer('minimize', 'pointerOver', $event)`、`pointercancel` → `setCaptionButtonPointer('minimize', 'normal', $event)`、`click` → `activateCaptionButton('maximize')`、`keydown` → `activateCaptionButton('maximize')`、`keyup` → `activateCaptionButton('maximize')`、`pointerenter` → `setCaptionButtonPointer('maximize', 'pointerOver', $event)`、`pointerleave` → `setCaptionButtonPointer('maximize', 'normal', $event)`、`pointerdown` → `setCaptionButtonPointer('maximize', 'pressed', $event)`、`pointerup` → `setCaptionButtonPointer('maximize', 'pointerOver', $event)`、`pointercancel` → `setCaptionButtonPointer('maximize', 'normal', $event)`、`click` → `activateCaptionButton('close')`、`keydown` → `activateCaptionButton('close')`、`keyup` → `activateCaptionButton('close')`、`pointerenter` → `setCaptionButtonPointer('close', 'pointerOver', $event)`、`pointerleave` → `setCaptionButtonPointer('close', 'normal', $event)`、`pointerdown` → `setCaptionButtonPointer('close', 'pressed', $event)`、`pointerup` → `setCaptionButtonPointer('close', 'pointerOver', $event)`、`pointercancel` → `setCaptionButtonPointer('close', 'normal', $event)`。

有 1 处宏表达式需要进一步解析，详见 source-contracts.json。

## ToggleButton

源码 [src/components/ToggleButton.vue](../src/components/ToggleButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `''` |
| ContentTemplate | `null` | `undefined` |
| ContentTransitions | `null` | `undefined` |
| IsChecked | `[Boolean, String]` | `false` |
| IsThreeState | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| RequestedTheme | `String` | `'Default'` |

声明事件为 `Click`、`Checked`、`Unchecked`、`Indeterminate`。

公开成员为 `IsChecked`、`IsEnabled`、`IsThreeState`、`RequestedTheme`、`Command`、`CommandParameter`、`ContentTemplate`、`ContentTransitions`、`Name`、`Content`、`Element`、`IsPressed`、`Focus`。

## ToggleSplitButton

源码 [src/components/ToggleSplitButton.vue](../src/components/ToggleSplitButton.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `null` | `''` |
| ContentTemplate | `null` | `undefined` |
| ContentTransitions | `null` | `undefined` |
| Flyout | `null` | `undefined` |
| IsChecked | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| RequestedTheme | `String` | `'Default'` |

声明事件为 `Click`、`IsCheckedChanged`。

公开成员为 `IsChecked`、`IsEnabled`、`RequestedTheme`、`ContentTemplate`、`ContentTransitions`、`Name`、`Content`、`Flyout`、`Element`、`Focus`。

## ToggleSwitch

源码 [src/components/ToggleSwitch.vue](../src/components/ToggleSwitch.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| IsOn | `[Boolean, String]` | `undefined` |
| Header | `[String, Number]` | `''` |
| OnContent | `[String, Number]` | `''` |
| OffContent | `[String, Number]` | `''` |
| IsEnabled | `[Boolean, String]` | `true` |
| FlowDirection | `String` | `''` |
| Width | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| modelValue | `Boolean` | `undefined` |
| onContent | `String` | `''` |
| offContent | `String` | `''` |
| disabled | `Boolean` | 未显式声明 |

声明事件为 `update:IsOn`、`Toggled`、`update:modelValue`。

公开成员为 `IsOn`、`IsEnabled`、`Element`。

模板事件处理器包括 `pointerdown` → `onWrapPointerDown`、`click` → `onWrapClick`、`keydown` → `onKeyDown`、`keyup` → `onKeyUp`、`focus` → `sound.focus`、`blur` → `onBlur`、`pointerdown` → `onDown`、`pointermove` → `onMove`、`pointerup` → `onUp`、`pointercancel` → `onCancel`、`lostpointercapture` → `onLostPointerCapture`。

## ToolTip

源码 [src/components/ToolTip.vue](../src/components/ToolTip.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Content | `[String, Number, Object]` | `'' as unknown` |
| ContentTemplate | `[String, Object, Function]` | `null` |
| ContentTransitions | `[String, Object, Array]` | `null` |
| IsOpen | `[Boolean, String]` | `false` |
| IsEnabled | `[Boolean, String]` | `true` |
| Placement | `String` | `'Top'` |
| PlacementTarget | `[Object, String] as import('vue').PropType<object \| string \| null>` | `null` |
| PlacementRect | `[Object, String] as import('vue').PropType<object \| string \| null>` | `null` |
| HorizontalOffset | `[String, Number]` | `undefined` |
| VerticalOffset | `[String, Number]` | `undefined` |
| Background | `[String, Object]` | `'{ThemeResource ToolTipBackgroundBrush}'` |
| Foreground | `[String, Object]` | `'{ThemeResource ToolTipForegroundBrush}'` |
| BorderBrush | `[String, Object]` | `'{ThemeResource ToolTipBorderBrush}'` |
| BorderThickness | `[String, Number]` | `1` |
| Padding | `[String, Number]` | `'9,6,9,8'` |
| FontFamily | `String` | `'{ThemeResource ContentControlThemeFontFamily}'` |
| FontSize | `[String, Number]` | `12` |
| MaxWidth | `[String, Number]` | `320` |
| MaxHeight | `[String, Number]` | `''` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| CornerRadius | `[String, Number]` | `'{ThemeResource ControlCornerRadius}'` |
| BackgroundSizing | `String` | `'InnerBorderEdge'` |
| HorizontalContentAlignment | `String` | `'Left'` |
| VerticalContentAlignment | `String` | `'Top'` |
| RequestedTheme | `String` | `'Default'` |

声明事件为 `update:IsOpen`、`Opened`、`Closed`。

公开成员为 `Controller`、`IsOpen`、`TemplateSettings`、`show`、`hide`、`updatePosition`。

## ToolTipService

源码 [src/components/ToolTipService.vue](../src/components/ToolTipService.vue)。

声明事件为 无静态声明。

公开成员为 无可静态解析的公开成员。

## TreeView

源码 [src/components/TreeView.vue](../src/components/TreeView.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| ItemsSource | `unknown[] \| string` | `undefined` |
| RootNodes | `unknown[] \| string` | `undefined` |
| SelectionMode | `TreeViewSelectionMode \| string` | `'Single'` |
| CanDragItems | `boolean \| string` | `true` |
| CanReorderItems | `boolean \| string` | `true` |
| AllowDrop | `boolean \| string` | `true` |
| SelectedItem | `unknown` | `undefined` |
| SelectedItems | `unknown[] \| string` | `undefined` |
| ItemTemplate | `unknown` | `() => ''` |
| ItemTemplateSelector | `unknown` | `() => ''` |
| ItemContainerStyle | `unknown` | `undefined` |
| ItemContainerStyleSelector | `unknown` | `undefined` |
| ItemContainerTransitions | `unknown` | `undefined` |
| FlowDirection | `string` | `'LeftToRight'` |
| IsEnabled | `boolean \| string` | `true` |
| HorizontalAlignment | `string` | `'Stretch'` |
| VerticalAlignment | `string` | `'Stretch'` |
| HorizontalContentAlignment | `string` | `'Stretch'` |
| VerticalContentAlignment | `string` | `'Center'` |
| Width | `string \| number` | `''` |
| Height | `string \| number` | `''` |
| MinWidth | `string \| number` | `''` |
| MinHeight | `string \| number` | `''` |
| MaxWidth | `string \| number` | `''` |
| MaxHeight | `string \| number` | `''` |
| Margin | `string \| number` | `''` |
| Padding | `string \| number` | `''` |
| Background | `string \| object` | `''` |
| BorderBrush | `string` | `''` |
| BorderThickness | `string \| number` | `''` |
| CornerRadius | `string \| number` | `''` |

声明事件为 `ItemInvoked`、`SelectionChanged`、`Expanding`、`Collapsed`、`DragItemsStarting`、`DragItemsCompleted`、`DragOver`、`Drop`、`update:ItemsSource`、`update:RootNodes`、`update:SelectedItem`、`update:SelectedItems`。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `focus` → `soundFocus`、`dragover` → `onRootDragOver`、`drop` → `onRootDrop`、`dragover` → `onViewportDragOver`、`drop` → `onViewportDrop`、`dragleave` → `onViewportDragLeave`、`focus` → `onRowFocus(entry)`、`click` → `onRowClick($event, entry)`、`pointerdown` → `onRowPointerDown($event, entry)`、`pointermove` → `onRowPointerMove($event, entry)`、`pointerup` → `onRowPointerUp($event)`、`pointercancel` → `onRowPointerCancel($event)`、`pointerleave` → `onRowPointerLeave($event, entry)`、`lostpointercapture` → `onRowLostPointerCapture($event)`、`keydown` → `onRowKeyDown($event, entry)`、`dragstart` → `onNativeDragStart($event, entry)`、`dragend` → `onNativeDragEnd($event)`、`pointerdown` → ``、`click` → `onMultiSelectClick(entry)`、`pointerdown` → `onChevronPointerDown($event, entry)`。

## VariableSizedWrapGrid

源码 [src/components/VariableSizedWrapGrid.vue](../src/components/VariableSizedWrapGrid.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Orientation | `String` | `'Vertical'` |
| ItemWidth | `[String, Number]` | `Number.NaN` |
| ItemHeight | `[String, Number]` | `Number.NaN` |
| MaximumRowsOrColumns | `[String, Number]` | `-1` |
| HorizontalChildrenAlignment | `String` | `'Left'` |
| VerticalChildrenAlignment | `String` | `'Top'` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Background | `[String, Object]` | `''` |
| Margin | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |

声明事件为 `update:Orientation`。

公开成员为 `Orientation`。

## Viewbox

源码 [src/components/Viewbox.vue](../src/components/Viewbox.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Child | `null` | `undefined` |
| Width | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `0` |
| MinHeight | `[String, Number]` | `0` |
| MaxWidth | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Visibility | `String` | `'Visible'` |
| Stretch | `String` | `'Uniform'` |
| StretchDirection | `String` | `'Both'` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |

声明事件为 `update:Child`、`update:Stretch`、`update:StretchDirection`。

公开成员为 `Child`、`Stretch`、`StretchDirection`、`DesiredSize`、`RenderSize`、`rootRef`。

## VirtualizingUniformGrid

源码 [src/components/VirtualizingUniformGrid.vue](../src/components/VirtualizingUniformGrid.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| items | `T[]` | 未显式声明 |
| selectedKey | `string` | 未显式声明 |
| itemKey | `(item: T) => string` | 未显式声明 |
| itemLabel | `(item: T) => string` | 未显式声明 |
| itemWidth | `number` | 未显式声明 |
| itemHeight | `number` | 未显式声明 |
| gap | `number` | 未显式声明 |
| padding | `number` | 未显式声明 |

声明事件为 `select`。

公开成员为 无可静态解析的公开成员。

模板事件处理器包括 `click` → `selectHit`、`keydown` → `navigate`、`pointerover` → `hoverTile`、`pointerout` → `leaveTile`、`wheel` → ``。

## WrapPanel

源码 [src/components/WrapPanel.vue](../src/components/WrapPanel.vue)。

| 属性 | 类型表达式 | 默认表达式 |
| --- | --- | --- |
| Orientation | `String` | `'Horizontal'` |
| ItemsStretch | `String` | `'None'` |
| ItemSpacing | `[String, Number]` | `0` |
| LineSpacing | `[String, Number]` | `0` |
| Padding | `[String, Number]` | `''` |
| Margin | `[String, Number]` | `''` |
| Width | `[String, Number]` | `''` |
| MinWidth | `[String, Number]` | `''` |
| MaxWidth | `[String, Number]` | `''` |
| Height | `[String, Number]` | `''` |
| MinHeight | `[String, Number]` | `''` |
| MaxHeight | `[String, Number]` | `''` |
| HorizontalAlignment | `String` | `'Stretch'` |
| VerticalAlignment | `String` | `'Stretch'` |
| Background | `[String, Object]` | `''` |
| Visibility | `String` | `'Visible'` |
| FlowDirection | `String` | `''` |
| Opacity | `[String, Number]` | `1` |

声明事件为 `update:Orientation`、`update:ItemsStretch`、`update:ItemSpacing`、`update:LineSpacing`、`update:Padding`。

公开成员为 `Element`、`Orientation`、`ItemsStretch`、`ItemSpacing`、`LineSpacing`、`Padding`。
