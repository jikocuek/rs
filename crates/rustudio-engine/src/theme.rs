//! The editor's look. The structure follows Roblox Studio's dark theme (dark
//! panels, a blue accent, Studio's "Select Color" (0.1, 0.6, 1) and "Hover
//! Over Color" (0.7, 0.9, 1)), restyled for a touch screen: a cooler ink
//! palette, rounder corners, soft shadows under menus and windows, an
//! accent outline on hover and press, and short fades on Android (desktop
//! keeps Studio's instant menus). rustudio's name and icons stay its own.

use egui::{Color32, CornerRadius, Margin, Stroke};

pub const BG: Color32 = Color32::from_rgb(21, 24, 33);
pub const PANEL: Color32 = Color32::from_rgb(21, 24, 33);
pub const PANEL_ALT: Color32 = Color32::from_rgb(38, 43, 56);
pub const PANEL_DARK: Color32 = Color32::from_rgb(28, 32, 43);
/// The menu bar.
pub const MENU_BAR: Color32 = Color32::from_rgb(31, 35, 48);
/// The selected ribbon tab / toggled tool.
pub const ACTIVE_TAB: Color32 = Color32::from_rgb(47, 54, 72);
pub const DIVIDER: Color32 = Color32::from_rgb(44, 50, 67);
pub const TEXT: Color32 = Color32::from_rgb(232, 235, 243);
pub const TEXT_DIM: Color32 = Color32::from_rgb(139, 146, 165);
pub const ACCENT: Color32 = Color32::from_rgb(76, 125, 255);
pub const SELECT: Color32 = Color32::from_rgb(77, 163, 255);
pub const SELECT_BG: Color32 = Color32::from_rgb(38, 64, 122);
pub const HOVER_BG: Color32 = Color32::from_rgb(45, 52, 70);
/// 3D hover outline (Studio's "Hover Over Color").
pub const HOVER_3D: Color32 = Color32::from_rgb(179, 230, 255);
pub const WARN: Color32 = Color32::from_rgb(240, 200, 90);
pub const ERROR: Color32 = Color32::from_rgb(240, 96, 86);

/// Fade time (seconds) for menus, windows, collapsing headers and the like.
/// Short fades on Android; desktop keeps Studio's instant menus.
const FADE: f32 = if cfg!(target_os = "android") { 0.14 } else { 0.0 };

pub fn apply(ctx: &egui::Context) {
    // eframe can report the system theme after app creation. Select our
    // dark style before customizing it so later frames keep using it.
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.global_style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL_DARK;
    v.extreme_bg_color = Color32::from_rgb(17, 19, 26);
    v.faint_bg_color = Color32::from_rgb(25, 28, 38);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = SELECT_BG;
    v.selection.stroke = Stroke::new(1.0, SELECT);
    v.hyperlink_color = SELECT;
    v.warn_fg_color = WARN;
    v.error_fg_color = ERROR;
    // Rounder, softer chrome: windows and menus float on a shadow.
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0, DIVIDER);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(100),
    };
    v.slider_trailing_fill = true;
    // Resting widgets sit flat; hover and press draw an accent outline.
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, DIVIDER);
    v.widgets.inactive.bg_fill = PANEL_ALT;
    v.widgets.inactive.weak_bg_fill = PANEL_ALT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, DIVIDER);
    v.widgets.hovered.bg_fill = HOVER_BG;
    v.widgets.hovered.weak_bg_fill = HOVER_BG;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT.gamma_multiply(0.6));
    v.widgets.active.bg_fill = SELECT_BG;
    v.widgets.active.weak_bg_fill = SELECT_BG;
    v.widgets.active.bg_stroke = Stroke::new(1.0, SELECT);
    v.widgets.open.bg_fill = ACTIVE_TAB;
    v.widgets.open.weak_bg_fill = ACTIVE_TAB;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(6);
    }
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 3.0);
    style.spacing.window_margin = Margin::same(8);
    style.spacing.menu_margin = Margin::same(6);
    style.animation_time = FADE;
    // Studio's scroll bars take their own strip beside the content (Qt);
    // egui's default floats them over it, covering the right edge of rows
    // (values, checkboxes, buttons) so they can't be clicked.
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    ctx.set_global_style(style);
}

pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let mut s = egui_dock::Style::from_egui(style);
    // Panels are rounded cards on the ink background.
    let top = CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 };
    s.tab_bar.bg_fill = PANEL_DARK;
    s.tab_bar.hline_color = DIVIDER;
    s.tab_bar.height = 24.0;
    s.tab_bar.corner_radius = top;
    // Studio's panels have a full-width title bar with the name centred.
    s.tab_bar.fill_tab_bar = true;
    s.tab.active.bg_fill = ACTIVE_TAB;
    s.tab.active.text_color = TEXT;
    s.tab.active.corner_radius = top;
    s.tab.focused.bg_fill = ACTIVE_TAB;
    s.tab.focused.text_color = TEXT;
    s.tab.focused.corner_radius = top;
    s.tab.inactive.bg_fill = PANEL_DARK;
    s.tab.inactive.text_color = TEXT_DIM;
    s.tab.inactive.corner_radius = top;
    s.tab.hovered.bg_fill = HOVER_BG;
    s.tab.hovered.corner_radius = top;
    s.tab.tab_body.bg_fill = PANEL;
    s.tab.tab_body.inner_margin = egui::Margin::same(4);
    s.separator.width = 2.0;
    s.separator.extra_interact_width = if cfg!(target_os = "android") { 20.0 } else { 8.0 };
    s.separator.color_idle = DIVIDER;
    s.separator.color_hovered = ACCENT;
    s.separator.color_dragged = SELECT;
    s.overlay.selection_color = ACCENT.gamma_multiply(0.4);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_style_survives_system_theme_changes() {
        let ctx = egui::Context::default();
        apply(&ctx);

        for system_theme in [egui::Theme::Light, egui::Theme::Dark, egui::Theme::Light] {
            let input = egui::RawInput {
                system_theme: Some(system_theme),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                assert_eq!(ctx.theme(), egui::Theme::Dark);
                assert!(ui.visuals().dark_mode);
                assert_eq!(ui.visuals().widgets.inactive.bg_fill, PANEL_ALT);
                assert_eq!(ui.visuals().override_text_color, Some(TEXT));
            });
            output.textures_delta.clear();
        }
    }
}
