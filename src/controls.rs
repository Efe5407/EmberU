// The video owns its full rectangle. Controls paint over it in fullscreen
// and occupy a separate, fixed-height strip in the watch layout.
fn transport_button(ui: &mut Ui, kind: &str, tip: &str) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(38., 38.), Sense::click());
    let p = ui.painter();
    let c = r.center();
    let ink = if res.is_pointer_button_down_on() {
        ACCENT
    } else {
        WHITE
    };
    let s = Stroke::new(1.8, ink);
    if res.hovered() || res.is_pointer_button_down_on() {
        p.circle_filled(c, 18., Color32::from_white_alpha(27));
    }
    let line = |a: Vec2, b: Vec2| {
        p.line_segment([c + a, c + b], s);
    };
    match kind {
        "play" => {
            p.add(Shape::convex_polygon(
                vec![c + vec2(-6., -10.), c + vec2(10., 0.), c + vec2(-6., 10.)],
                ink,
                Stroke::NONE,
            ));
        }
        "pause" => {
            for x in [-4.5, 4.5] {
                p.rect_filled(
                    Rect::from_center_size(c + vec2(x, 0.), vec2(5., 18.)),
                    1,
                    ink,
                );
            }
        }
        "back" | "forward" => {
            let dir = if kind == "back" { 1. } else { -1. };
            p.add(Shape::line(
                (0..=30)
                    .map(|n| {
                        let a = -2.32 + n as f32 * 0.18;
                        c + vec2(dir * a.cos(), a.sin()) * 11.
                    })
                    .collect(),
                s,
            ));
            p.add(Shape::convex_polygon(
                vec![
                    c + vec2(-10. * dir, -5.),
                    c + vec2(-9. * dir, -13.),
                    c + vec2(-3. * dir, -7.),
                ],
                ink,
                Stroke::NONE,
            ));
            p.text(
                c + vec2(0., 1.),
                Align2::CENTER_CENTER,
                "10",
                bold(10.),
                ink,
            );
        }
        "volume" | "mute" => {
            p.rect_filled(
                Rect::from_center_size(c + vec2(-8., 0.), vec2(5., 8.)),
                1,
                ink,
            );
            p.add(Shape::convex_polygon(
                vec![
                    c + vec2(-7., -4.),
                    c + vec2(-1., -9.),
                    c + vec2(-1., 9.),
                    c + vec2(-7., 4.),
                ],
                ink,
                Stroke::NONE,
            ));
            if kind == "mute" {
                line(vec2(4., -4.), vec2(11., 4.));
                line(vec2(4., 4.), vec2(11., -4.))
            } else {
                for radius in [6., 11.] {
                    p.add(Shape::line(
                        (0..=14)
                            .map(|n| {
                                let a = -0.8 + n as f32 * 0.114;
                                c + vec2(a.cos(), a.sin()) * radius - vec2(1., 0.)
                            })
                            .collect(),
                        s,
                    ));
                }
            }
        }
        _ => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    let (a, b) = if kind == "expand" {
                        (10., 3.)
                    } else {
                        (3., 10.)
                    };
                    line(vec2(x * a, y * a), vec2(x * b, y * a));
                    line(vec2(x * a, y * a), vec2(x * a, y * b));
                }
            }
        }
    }
    res.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
        .clicked()
}

impl App {
    fn mute(&mut self) {
        if self.prefs.volume > 0. {
            self.last_volume = self.prefs.volume;
            self.prefs.volume = 0.
        } else {
            self.prefs.volume = self.last_volume
        }
    }
    fn controls(&mut self, ui: &mut Ui, video: Rect) {
        let full = self.full || self.extra.pip;
        let panel = if full {
            video.with_min_y(video.bottom() - 62.)
        } else {
            ui.allocate_exact_size(vec2(video.width(), 78.), Sense::hover())
                .0
        };
        let visible = !full
            || Popup::is_any_open(ui.ctx())
            || self.tab().paused
            || self.frame.is_none()
            || self.seeking.is_some()
            || ui.input(|i| {
                i.pointer.time_since_last_movement() < 2.4
                    || i.pointer.any_down()
                    || i.pointer.hover_pos().is_some_and(|pt| panel.contains(pt))
                    || i.key_pressed(Key::M)
            });
        let fade = if full {
            ui.ctx()
                .animate_bool_with_time(Id::unique("transport"), visible, 0.16)
        } else {
            1.
        };
        if fade <= 0. {
            ui.ctx().set_cursor_icon(CursorIcon::None);
            return;
        }
        ui.scope_builder(UiBuilder::new().max_rect(panel), |ui| {
            ui.set_opacity(fade);
            if full {
                ui.interact(panel, ui.scope_id().with("backdrop"), Sense::click());
                ui.painter()
                    .rect_filled(panel, 0, Color32::from_black_alpha(174));
                let title_rect = Rect::from_min_size(
                    video.left_top() + vec2(28., 24.),
                    vec2((video.width() - 56.).min(740.), 38.),
                );
                let title = self.tab().title();
                let width = ui
                    .painter()
                    .layout_no_wrap(title.to_owned(), med(16.), WHITE)
                    .size()
                    .x
                    + 30.;
                let title_rect =
                    title_rect.with_max_x(title_rect.left() + width.min(title_rect.width()));
                ui.painter()
                    .rect_filled(title_rect, 11, Color32::from_black_alpha(158));
                elide(
                    ui,
                    title_rect.shrink2(vec2(15., 0.)),
                    title,
                    med(16.),
                    WHITE,
                );
            }
            let content = panel.shrink2(if full { vec2(16., 0.) } else { vec2(3., 3.) });
            ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
                if full {
                    ui.spacing_mut().item_spacing.y = 0.;
                }
                let w = content.width();
                let len = self.tab().data.duration;
                let mut pos = self.seeking.unwrap_or(self.tab().pos);
                let (bar, drag) = ui.allocate_exact_size(
                    vec2(w, if full { 19. } else { 24. }),
                    Sense::click_and_drag(),
                );
                let at = |x: f32| ((x - bar.left()) / bar.width()).clamp(0., 1.) as f64 * len;
                if len > 0.
                    && (drag.dragged() || drag.clicked() || drag.drag_stopped())
                    && let Some(pt) = drag.interact_pointer_pos()
                {
                    pos = at(pt.x);
                    self.seeking = Some(pos);
                    if drag.drag_stopped() || drag.clicked() {
                        self.seeking = None;
                        self.seek(pos)
                    }
                }
                let hot = drag.hovered() || drag.dragged();
                let end = bar.left() + w * (pos / len.max(1.)).clamp(0., 1.) as f32;
                let track =
                    Rect::from_center_size(bar.center(), vec2(w, if hot { 5. } else { 3. }));
                let p = ui.painter();
                p.rect_filled(track, 3, Color32::from_white_alpha(56));
                if end > bar.left() {
                    p.rect_filled(track.with_max_x(end), 3, ACCENT);
                }
                let chapters = crate::polish::chapters(&self.tab().data.description, len);
                for (t, _) in &chapters {
                    let x = bar.left() + w * (*t / len) as f32;
                    p.line_segment(
                        [pos2(x, track.top() - 1.), pos2(x, track.bottom() + 1.)],
                        Stroke::new(2., Color32::BLACK),
                    );
                }
                p.circle_filled(
                    pos2(end, bar.center().y),
                    if hot { 7. } else { 4. },
                    if hot { WHITE } else { ACCENT },
                );
                if hot
                    && len > 0.
                    && let Some(pt) = ui.input(|i| i.pointer.hover_pos())
                {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let seconds = at(pt.x);
                    if let Some((_, name)) = chapters.iter().rev().find(|(t, _)| *t <= seconds) {
                        let rr = Rect::from_center_size(
                            pos2(
                                pt.x.clamp(bar.left() + 125., bar.right() - 125.),
                                bar.top() - 156.,
                            ),
                            vec2(246., 26.),
                        );
                        p.rect_filled(rr, 6, Color32::from_black_alpha(230));
                        elide(ui, rr.shrink(4.), name, med(13.), WHITE);
                    }
                    let tile = self.tab().data.storyboard.as_ref().map(|b| b.tile(seconds));
                    let center = pos2(
                        pt.x.clamp(bar.left() + 96., bar.right() - 96.),
                        bar.top() - 22.,
                    );
                    if let Some((url, uv)) = tile {
                        let preview =
                            Rect::from_center_size(center - vec2(0., 66.), vec2(176., 99.));
                        p.rect_filled(preview.expand(2.), 8, Color32::from_black_alpha(216));
                        if let Some(texture) = self.thumb(&url) {
                            let inset = Vec2::splat(0.5) / texture.resolution_vec2();
                            Image::from_texture(&texture)
                                .uv(uv.shrink2(inset))
                                .corner_radius(6)
                                .paint_at(ui, preview);
                        } else {
                            Spinner::new().color(WHITE).paint_at(
                                ui,
                                Rect::from_center_size(preview.center(), Vec2::splat(22.)),
                            );
                        }
                    }
                    p.rect_filled(
                        Rect::from_center_size(center, vec2(84., 30.)),
                        8,
                        Color32::from_black_alpha(230),
                    );
                    p.text(
                        center,
                        Align2::CENTER_CENTER,
                        time(seconds),
                        med(14.),
                        WHITE,
                    );
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.;
                    let paused = self.tab().paused;
                    if transport_button(
                        ui,
                        if paused { "play" } else { "pause" },
                        if paused {
                            "Play   Space"
                        } else {
                            "Pause   Space"
                        },
                    ) {
                        self.play_pause()
                    }
                    if transport_button(ui, "back", "Back 10 seconds") {
                        self.skip_by(-10.)
                    }
                    if transport_button(ui, "forward", "Forward 10 seconds") {
                        self.skip_by(10.)
                    }
                    ui.add_space(8.);
                    ui.label(txt(&time(pos), 14., WHITE));
                    ui.label(txt(&format!(" / {}", time(len)), 14., MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if transport_button(
                            ui,
                            if full { "collapse" } else { "expand" },
                            if full {
                                "Exit fullscreen   Esc"
                            } else {
                                "Fullscreen   F"
                            },
                        ) {
                            self.toggle_full()
                        }
                        ui.add_space(9.);
                        if w > 530. {
                            ui.menu_button(txt("•••", 15., WHITE), |ui| {
                                if !full {
                                    if ui
                                        .button(if self.extra.theater {
                                            "Standard view    T"
                                        } else {
                                            "Theater mode    T"
                                        })
                                        .clicked()
                                    {
                                        self.extra.theater = !self.extra.theater;
                                        ui.close();
                                    }
                                    if ui.button("Picture in picture    P").clicked() {
                                        self.toggle_pip();
                                        ui.close();
                                    }
                                }
                                ui.menu_button(format!("Speed   {}×", self.prefs.speed), |ui| {
                                    for speed in [0.5, 0.75, 1., 1.25, 1.5, 1.75, 2.] {
                                        if ui
                                            .selectable_value(
                                                &mut self.prefs.speed,
                                                speed,
                                                format!("{speed}×"),
                                            )
                                            .clicked()
                                        {
                                            ui.close();
                                        }
                                    }
                                });
                                if !chapters.is_empty() {
                                    ui.menu_button("Chapters", |ui| {
                                        ScrollArea::vertical().max_height(250.).show(ui, |ui| {
                                            for (at, name) in &chapters {
                                                if ui
                                                    .button(format!("{}   {name}", time(*at)))
                                                    .clicked()
                                                {
                                                    self.seek(*at);
                                                    ui.close();
                                                }
                                            }
                                        });
                                    });
                                }
                            })
                            .response
                            .on_hover_text("Playback options");
                        }
                        if w < 485. {
                            return;
                        }
                        if let Some(s) = &self.tab().data.streams
                            && s.quality != "local"
                        {
                            let choices = s.choices.clone();
                            let height = s.height;
                            let chosen = self.tab().resolution;
                            let mut next = chosen;
                            let label = if chosen.is_none() && w > 610. {
                                format!("Auto · {height}p")
                            } else {
                                format!("{height}p")
                            };
                            ui.add_enabled_ui(!self.tab().busy, |ui| {
                                ui.menu_button(txt(&label, 13., WHITE), |ui| {
                                    ui.set_min_width(145.);
                                    ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                                        cap(ui, "QUALITY");
                                        if ui.selectable_value(&mut next, None, "Auto").clicked() {
                                            ui.close()
                                        }
                                        ui.separator();
                                        for r in choices.iter() {
                                            if ui
                                                .selectable_value(
                                                    &mut next,
                                                    Some(r.height),
                                                    format!("{}p", r.height),
                                                )
                                                .clicked()
                                            {
                                                ui.close()
                                            }
                                        }
                                    });
                                })
                                .response
                                .on_hover_text("Video quality");
                            });
                            if next != chosen {
                                self.set_quality(next)
                            }
                            ui.add_space(8.);
                        }
                        if w < 620. {
                            return;
                        }
                        let (r, response) = ui.allocate_exact_size(
                            vec2(if w > 590. { 100. } else { 64. }, 32.),
                            Sense::click_and_drag(),
                        );
                        if (response.dragged() || response.clicked())
                            && let Some(pt) = response.interact_pointer_pos()
                        {
                            self.prefs.volume = ((pt.x - r.left()) / r.width()).clamp(0., 1.)
                        }
                        let x = r.left() + self.prefs.volume * r.width();
                        let end = pos2(x, r.center().y);
                        let p = ui.painter();
                        p.line_segment(
                            [r.left_center(), r.right_center()],
                            Stroke::new(4., Color32::from_white_alpha(55)),
                        );
                        p.line_segment([r.left_center(), end], Stroke::new(4., WHITE));
                        p.circle_filled(end, 5., WHITE);
                        response.on_hover_text(format!("Volume {:.0}%", self.prefs.volume * 100.));
                        let muted = self.prefs.volume == 0.;
                        if transport_button(
                            ui,
                            if muted { "mute" } else { "volume" },
                            if muted { "Unmute   M" } else { "Mute   M" },
                        ) {
                            self.mute()
                        }
                    });
                });
            });
        });
    }
}
