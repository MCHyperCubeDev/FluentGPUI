# Windows 材质

`material::apply(window, backdrop, theme)` 使用 GPUI 窗口的 HWND。

| 材质 | 实现 | 系统条件 |
| --- | --- | --- |
| Solid | 清除 DWM 与 Win32 Accent 状态 | 所有平台 |
| Mica | DWMWA_SYSTEMBACKDROP_TYPE 的 MAINWINDOW，旧版尝试 Mica 属性 | Windows 11 |
| MicaAlt | DWMWA_SYSTEMBACKDROP_TYPE 的 TABBEDWINDOW | Windows 11 22H2+ |
| Acrylic | DWM TRANSIENTWINDOW，失败后尝试 Win32 Acrylic | Windows 10 1809+，实际效果由系统策略决定 |
| ThinAcrylic | Win32 Acrylic，较低的染色透明度 | 同上 |

ThinAcrylic 当前是低染色透明度的 Win32 实现，未使用 WinUI 3 DesktopAcrylicController 的 Thin 配方，因此不能宣称视觉完全一致。

调用返回 `BackdropStatus`。原生效果失败、非 Windows 系统或高对比度模式会回退到不透明主题背景，原因保留在状态中。系统可能在关闭透明效果或节能时自行限制材质。当前未订阅系统策略变化，应用应在设置变更后重新调用 apply。

使用 `material::surface(theme, &status)` 绘制窗口根视图。原生材质生效时根视图保持透明，否则使用实色。`Root` 的公共背景也设为透明，具体窗口自行绘制表面，避免遮住 DWM 材质。

`AcrylicBrush::panel` 是控件层染色面板，只能透出已经存在的宿主背景。它不对相邻 GPUI 控件进行背后采样或局部模糊，也未实现 WinUI 的噪点和亮度混合。浮出层的完整 In-App Acrylic 仍待实现。

运行 Gallery，可分别选择纯色、Mica、Mica Alt、亚克力和薄亚克力，并切换明暗主题。验收需要在 Windows 图形桌面查看材质、拖动窗口、关闭系统透明效果和切换高对比度。目前自动构建只能验证 Windows 类型检查、链接和逻辑测试。
