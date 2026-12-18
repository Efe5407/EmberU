use eframe::egui::{self, *};
use fastframe_fonts::{FontSetup, Primary, Weight};
// Zed One Dark overrides are straight sRGB RRGGBBAA; egui stores premultiplied color.
const fn rgba(value: u32) -> Color32 {
    let [r, g, b, a] = value.to_be_bytes();
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

pub const WHITE: Color32 = rgba(0xf2f4f8ff);
pub const BODY: Color32 = rgba(0xd5dae3ff);
pub const MUTED: Color32 = rgba(0xabb2bfff);
pub const ACCENT: Color32 = rgba(crate::icon::CRIMSON);
pub const MINT: Color32 = rgba(0x98c379ff);
pub const BASE: Color32 = rgba(0x1c202673);
pub const PANEL: Color32 = rgba(0x1c20266d);
pub const PANEL_FOCUS: Color32 = rgba(0xe6192488);
pub const TAB_BAR: Color32 = rgba(0x1c20266e);
pub const TAB_ACTIVE: Color32 = rgba(0x282c34c4);
pub const TOOLBAR: Color32 = rgba(0x282c34a1);

pub const ACTIVE_LINE: Color32 = rgba(0x2c313c78);

pub const LINE: Color32 = rgba(0xffffff1d);
pub const HAIRLINE: Color32 = rgba(0xffffff12);
pub const FOCUS: Color32 = rgba(0xe6192499);
pub const RAISED: Color32 = rgba(0x282c34f8);
pub const INK: Color32 = rgba(0x1c202698);
pub const TILE: Color32 = rgba(0x2c313c80);
pub const HOVER: Color32 = rgba(0x353b48a0);
pub const ACTIVE: Color32 = rgba(0x3e4451b8);
pub struct Palette {
    pub white: Color32,
    pub body: Color32,
    pub muted: Color32,
    pub mint: Color32,
    pub base: Color32,
    pub panel: Color32,
    pub panel_focus: Color32,
    pub tab_bar: Color32,
    pub tab_active: Color32,
    pub toolbar: Color32,
    pub active_line: Color32,
    pub line: Color32,
    pub hairline: Color32,
    pub raised: Color32,
    pub ink: Color32,
    pub tile: Color32,
    pub hover: Color32,
    pub active: Color32,
}
impl Palette {
    pub fn for_ui(ui: &Ui) -> Self {
        Self::new(!ui.visuals().dark_mode)
    }
    fn new(light: bool) -> Self {
        Self {
            white: if light { rgba(0x20242bff) } else { WHITE },
            body: if light { rgba(0x313741ff) } else { BODY },
            muted: if light { rgba(0x515864ff) } else { MUTED },
            mint: if light { rgba(0x226838ff) } else { MINT },
            base: if light { rgba(0xcbd0d798) } else { BASE },
            panel: if light { rgba(0xc1c7cf92) } else { PANEL },
            panel_focus: if light { rgba(0xce15235e) } else { PANEL_FOCUS },
            tab_bar: if light { rgba(0xbfc5ce91) } else { TAB_BAR },
            tab_active: if light { rgba(0xe4e8edbe) } else { TAB_ACTIVE },
            toolbar: if light { rgba(0xd3d8df95) } else { TOOLBAR },
            active_line: if light { rgba(0x22273312) } else { ACTIVE_LINE },
            line: if light { rgba(0x1924322b) } else { LINE },
            hairline: if light { rgba(0x1924321c) } else { HAIRLINE },
            raised: if light { rgba(0xe0e4e9fc) } else { RAISED },
            ink: if light { rgba(0xdde2e89f) } else { INK },
            tile: if light { rgba(0xe4e8ef62) } else { TILE },
            hover: if light { rgba(0xb2bed04a) } else { HOVER },
            active: if light { rgba(0x9facbf62) } else { ACTIVE },
        }
    }
}
pub fn setup(ctx: &Context, light: bool) {
    ctx.set_fonts(
        FontSetup::default()
            .primary(Primary::Inter)
            .system_fallbacks(false)
            .weights(&[Weight::Regular, Weight::Medium, Weight::SemiBold])
            .definitions(),
    );
    apply_theme(ctx, light);
}
pub fn apply_theme(ctx: &Context, light: bool) {
    ctx.set_theme(if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
    ctx.send_viewport_cmd(ViewportCommand::SetTheme(if light {
        SystemTheme::Light
    } else {
        SystemTheme::Dark
    }));
    let colors = Palette::new(light);
    let name = if light { "Frost" } else { "One Dark" };
    // Give Fastframe's own controls the same palette as the reader's painted panels.
    let theme = fastframe_ui::Theme::fastframe();
    let mut c = if light { theme.light } else { theme.dark };
    c.name = name.into();
    c.background = colors.base;
    c.foreground = colors.body;
    c.border = colors.line;
    c.input = colors.line;
    c.ring = FOCUS;
    c.caret = ACCENT;
    c.selection = rgba(0xe619244d);
    c.muted = colors.tile;
    c.muted_foreground = colors.muted;
    c.accent = colors.hover;
    c.accent_foreground = colors.white;
    c.popover = colors.raised;
    c.popover_foreground = colors.white;
    c.overlay = rgba(0x10131882);
    c.primary = fastframe_ui::Fill {
        background: ACCENT,
        hover: rgba(0xff3539ff),
        active: rgba(0xbf101aff),
        foreground: rgba(0x161b22ff),
    };
    c.button.primary = c.primary;
    c.button.default = fastframe_ui::Fill {
        background: colors.tile,
        hover: colors.hover,
        active: colors.active,
        foreground: colors.body,
    };
    c.secondary = c.button.default;
    c.button.secondary = c.secondary;
    c.controls.slider_bar = ACCENT;
    c.controls.slider_thumb = colors.white;
    c.tab.background = Color32::TRANSPARENT;
    c.tab.active = colors.tab_active;
    c.tab.bar = colors.tab_bar;
    c.tab.foreground = colors.muted;
    c.tab.active_foreground = colors.white;
    c.bars.title = colors.base;
    c.bars.title_border = colors.line;
    c.bars.status = colors.base;
    c.bars.status_border = colors.hairline;
    c.bars.toolbar = colors.toolbar;
    c.sidebar.background = colors.panel;
    c.sidebar.foreground = colors.body;
    c.sidebar.accent = colors.active;
    c.sidebar.border = colors.hairline;
    c.window_border = colors.line;
    let theme = fastframe_ui::Theme::uniform(name, c);
    fastframe_ui::set_look(ctx, fastframe_ui::Look::fastframe().with_theme(theme));
    ctx.global_style_mut(|s| {
        s.visuals.override_text_color = Some(colors.body);
        s.visuals.hyperlink_color = ACCENT;
        s.visuals.window_fill = colors.raised;
        s.visuals.window_stroke = Stroke::new(1., colors.line);
        s.visuals.panel_fill = colors.panel;
        s.visuals.extreme_bg_color = colors.ink;
        s.visuals.faint_bg_color = colors.active_line;
        s.visuals.selection.bg_fill = rgba(0xe619244d);
        s.visuals.selection.stroke = Stroke::new(1., colors.white);
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1., colors.line);
        for (state, fill, border) in [
            (&mut s.visuals.widgets.inactive, colors.tile, colors.line),
            (
                &mut s.visuals.widgets.hovered,
                colors.hover,
                colors.panel_focus,
            ),
            (&mut s.visuals.widgets.active, colors.active, FOCUS),
            (&mut s.visuals.widgets.open, colors.tab_active, FOCUS),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1., border);
            state.fg_stroke.color = colors.white;
        }
        s.spacing.item_spacing = vec2(8., 5.);
        s.spacing.button_padding = vec2(9., 6.);
        s.text_styles.insert(TextStyle::Body, reg(15.));
        s.text_styles.insert(TextStyle::Button, med(14.));
        s.text_styles.insert(TextStyle::Heading, bold(24.));
        s.text_styles.insert(TextStyle::Small, reg(12.));
    });
}
pub fn reg(sz: f32) -> FontId {
    Weight::Regular.font_id(sz)
}
pub fn med(sz: f32) -> FontId {
    Weight::Medium.font_id(sz)
}
pub fn bold(sz: f32) -> FontId {
    Weight::SemiBold.font_id(sz)
}
pub fn txt(t: &str, size: f32, color: Color32) -> RichText {
    RichText::new(t).font(med(size)).color(color)
}
pub fn cap(ui: &mut Ui, t: &str) {
    let colors = Palette::for_ui(ui);
    ui.label(
        RichText::new(t)
            .font(bold(11.))
            .color(colors.muted)
            .extra_letter_spacing(1.4),
    );
}
// A fine neutral rim catches the light along the upper edge of the glass.
pub fn rim(p: &Painter, r: Rect, radius: u8, lit: bool) {
    let colors = Palette::new(p.ctx().theme() == egui::Theme::Light);
    let c = if lit {
        Color32::from_rgba_unmultiplied(255, 255, 255, 48)
    } else {
        colors.line
    };
    p.rect_stroke(r, radius, Stroke::new(1., c), StrokeKind::Inside);
    let inset = f32::from(radius);
    if r.width() > 2. * inset {
        p.hline(
            r.left() + inset..=r.right() - inset,
            r.top() + 0.5,
            Stroke::new(1., Color32::from_white_alpha(if lit { 30 } else { 10 })),
        );
    }
}
pub fn card(ui: &Ui) -> Frame {
    let colors = Palette::for_ui(ui);
    Frame::NONE
        .fill(colors.tile)
        .corner_radius(12)
        .stroke(Stroke::new(1., colors.line))
        .inner_margin(16)
}
pub fn rule(ui: &mut Ui) {
    let colors = Palette::for_ui(ui);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter()
        .hline(r.x_range(), r.center().y, Stroke::new(1., colors.hairline));
}
pub fn icon(p: &Painter, center: Pos2, name: &str, c: Color32) {
    let o = center - vec2(10., 10.);
    let s = Stroke::new(1.6, c);
    let line = |v: &[(f32, f32)]| {
        p.add(Shape::line(
            v.iter().map(|&(x, y)| o + vec2(x, y)).collect(),
            s,
        ));
    };
    match name {
        "search" => {
            p.circle_stroke(o + vec2(8., 8.), 6., s);
            line(&[(12.5, 12.5), (18., 18.)])
        }
        "channels" => {
            p.rect_stroke(
                Rect::from_min_max(o + vec2(2., 6.), o + vec2(18., 18.)),
                3,
                s,
                StrokeKind::Inside,
            );
            line(&[(5., 2.5), (15., 2.5)]);
            line(&[(8., 10.), (12., 12.), (8., 14.), (8., 10.)])
        }
        "plus" => {
            line(&[(3., 10.), (17., 10.)]);
            line(&[(10., 3.), (10., 17.)])
        }
        "reload" => {
            p.add(Shape::line(
                (0..29)
                    .map(|n| {
                        let a = n as f32 * 0.19;
                        center + vec2(a.cos(), a.sin()) * 7.
                    })
                    .collect(),
                s,
            ));
            line(&[(10., 5.), (15., 5.), (15., 0.)])
        }
        "paste" => {
            p.rect_stroke(
                Rect::from_min_max(o + vec2(3., 4.), o + vec2(17., 19.)),
                3,
                s,
                StrokeKind::Inside,
            );
            p.rect_filled(
                Rect::from_center_size(o + vec2(10., 4.), vec2(8., 4.)),
                1,
                c,
            );
            line(&[(7., 10.), (13., 10.)]);
            line(&[(7., 14.), (11., 14.)])
        }
        "left" => line(&[(12., 4.), (6., 10.), (12., 16.)]),
        "right" => line(&[(7., 4.), (13., 10.), (7., 16.)]),
        "down" => line(&[(5., 8.), (10., 13.), (15., 8.)]),
        "arrow" => {
            line(&[(4., 10.), (16., 10.)]);
            line(&[(11., 5.), (16., 10.), (11., 15.)])
        }
        "panel" => {
            p.rect_stroke(
                Rect::from_center_size(center, vec2(17., 15.)),
                3,
                s,
                StrokeKind::Inside,
            );
            line(&[(7., 3.), (7., 17.)])
        }
        "settings" => {
            for (x, y) in [(7., 6.), (13., 14.)] {
                line(&[(2., y), (x - 2., y)]);
                line(&[(x + 2., y), (18., y)]);
                p.circle_stroke(o + vec2(x, y), 2.2, s);
            }
        }
        "home" => line(&[
            (2.5, 9.),
            (10., 2.5),
            (17.5, 9.),
            (17.5, 17.5),
            (12., 17.5),
            (12., 12.),
            (8., 12.),
            (8., 17.5),
            (2.5, 17.5),
            (2.5, 9.),
        ]),
        "save" | "saved" => {
            let pts = vec![
                (4., 3.),
                (16., 3.),
                (16., 18.),
                (10., 14.),
                (4., 18.),
                (4., 3.),
            ];
            line(&pts);
            if name == "saved" {
                p.rect_filled(
                    Rect::from_min_max(o + vec2(4., 3.), o + vec2(16., 14.)),
                    1,
                    c,
                );
            }
        }
        "api" => {
            line(&[(6., 5.), (1., 10.), (6., 15.)]);
            line(&[(14., 5.), (19., 10.), (14., 15.)]);
            line(&[(12., 3.), (8., 17.)])
        }
        "download" => {
            line(&[(10., 2.), (10., 13.)]);
            line(&[(5.5, 8.5), (10., 13.), (14.5, 8.5)]);
            line(&[(3., 13.), (3., 17.5), (17., 17.5), (17., 13.)]);
        }
        "history" => {
            p.circle_stroke(center, 7.4, s);
            line(&[(10., 5.), (10., 10.), (14., 12.)])
        }
        "close" => {
            line(&[(5., 5.), (15., 15.)]);
            line(&[(15., 5.), (5., 15.)])
        }
        "book" => {
            line(&[
                (2., 3.5),
                (6., 3.5),
                (10., 5.),
                (14., 3.5),
                (18., 3.5),
                (18., 16.),
                (14., 16.),
                (10., 17.5),
                (6., 16.),
                (2., 16.),
                (2., 3.5),
            ]);
            line(&[(10., 5.), (10., 17.)])
        }
        _ => {
            p.circle_filled(center, 1.6, c);
        }
    }
}
pub fn tool(ui: &mut Ui, name: &str, tip: &str, on: bool) -> bool {
    let colors = Palette::for_ui(ui);
    let (r, res) = ui.allocate_exact_size(vec2(32., 32.), Sense::click());
    if on && res.is_pointer_button_down_on() {
        ui.painter().rect_filled(r, 8, colors.active);
    } else if on && (res.hovered() || res.has_focus()) {
        ui.painter().rect_filled(r, 8, colors.hover);
        if res.has_focus() {
            ui.painter()
                .rect_stroke(r, 8, Stroke::new(1., FOCUS), StrokeKind::Inside);
        }
    }
    icon(
        ui.painter(),
        r.center(),
        name,
        if !on {
            Color32::from_gray(77)
        } else if name == "saved" {
            ACCENT
        } else {
            colors.body
        },
    );
    on && res
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
        .clicked()
}
pub fn elide(ui: &Ui, r: Rect, t: &str, font: FontId, color: Color32) {
    let mut job = egui::text::LayoutJob::simple(t.into(), font, color, r.width().max(8.));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter()
        .galley(pos2(r.left(), r.center().y - g.size().y * 0.5), g, color);
}
pub fn cover(ui: &Ui, tex: &TextureHandle, r: Rect, corner: u8) {
    let ratio = (r.width() / r.height()) / tex.aspect_ratio();
    let v = vec2(ratio.min(1.), (1. / ratio).min(1.));
    let uv = Rect::from_center_size(pos2(0.5, 0.5), v);
    egui::Image::from_texture(tex)
        .uv(uv)
        .corner_radius(corner)
        .paint_at(ui, r);
}
