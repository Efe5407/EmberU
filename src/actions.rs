impl App {
    pub fn download_button(&mut self, ui: &mut Ui, i: &Item) {
        let cap = self
            .tab()
            .resolution
            .filter(|_| self.tab().page == i.page())
            .unwrap_or(self.prefs.quality);
        if ui
            .button("Download")
            .on_hover_text(format!("Save MP4 up to {cap}p in Downloads / Ember"))
            .clicked()
        {
            let message = self.downloads.enqueue(i, cap);
            self.notify(message);
            ui.ctx().request_repaint();
        }
    }
    pub fn check_updates(&mut self) {
        if self.extra.updates.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.extra.updates = Some(rx);
        self.extra.status = "Checking…".into();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ =
                tx.send(crate::polish::latest().unwrap_or_else(|_| "Update check failed".into()));
            ctx.request_repaint();
        });
    }
    fn remove_playlist(&mut self, id: i64, item: &str) {
        if let Some(u) = self.check(self.db.remove_item(id, item)) {
            self.notify("Removed from playlist");
            self.extra.undo = Some(u);
        }
        self.refresh_local();
    }
    fn item_menu(&mut self, ui: &mut Ui, i: &Item, list: Option<i64>) -> bool {
        let mut changed = false;
        if ui.button("Open in background tab").clicked() {
            self.background(i.page());
            ui.close();
        }
        if ui.button("Open in browser").clicked() {
            ui.ctx().open_url(OpenUrl::new_tab(i.page().url()));
            ui.close();
        }
        if i.is_channel {
            return false;
        }
        self.download_button(ui, i);
        if ui.button("Add to queue").clicked() {
            self.extra.queue.push_back(i.clone());
            self.notify("Added to queue");
            ui.close();
        }
        if let Some(l) = list
            && ui.button("Remove from playlist").clicked()
        {
            self.remove_playlist(l, &i.id);
            ui.close();
            return true;
        }
        ui.separator();
        let watched = self.db.watched(&i.id);
        let in_history =
            watched || self.db.resume_point(&i.id).0 > 0. || self.tab().page == Page::History;
        let remove = in_history && ui.button("Remove from history").clicked();
        if remove
            || ui
                .button(if watched {
                    "Mark as unwatched"
                } else {
                    "Mark as watched"
                })
                .clicked()
        {
            let mark = !remove && !watched;
            if let Some(old) = self.check(self.db.history_change(i, mark)) {
                for t in &mut self.tabs {
                    if t.page == i.page() {
                        t.suppress_record = true;
                    }
                }
                self.notify(if remove {
                    "Removed from history"
                } else if mark {
                    "Marked as watched"
                } else {
                    "Marked as unwatched"
                });
                if !mark {
                    self.extra.undo = old;
                }
                self.invalidate_home();
                self.refresh_local();
                changed = matches!(self.tab().page, Page::History | Page::Home);
            }
            ui.close();
        }
        if matches!(self.tab().page, Page::Home | Page::Watch(_)) {
            let ignore = ui.button("Not interested").clicked();
            if ignore
                || (!i.owner.is_empty() && ui.button("Don’t recommend this channel").clicked())
            {
                self.notify("Recommendation hidden");
                self.extra.undo = Some(if ignore {
                    self.prefs.ignored.push(i.id.clone());
                    crate::store::Undo::Ignore(i.id.clone())
                } else {
                    self.prefs.blocked.push(i.owner.clone());
                    crate::store::Undo::Block(i.owner.clone())
                });
                self.invalidate_home();
                ui.close();
            }
        }
        changed
    }
    pub fn toggle_pip(&mut self) {
        self.extra.pip = !self.extra.pip;
        self.ctx.request_repaint_of(ViewportId::ROOT);
    }
    fn floating_video(&mut self) {
        let ctx = self.ctx.clone();
        let id = ViewportId::from_hash_of("ember-floating");
        let builder = ViewportBuilder::default()
            .with_title("Ember · Picture in picture")
            .with_always_on_top()
            .with_resizable(true)
            .with_taskbar(false)
            .with_min_inner_size([380., 214.])
            .with_inner_size([480., 270.]);
        ctx.show_viewport_immediate(id, builder, |ui, _| {
            if ui.input(|i| {
                i.viewport().close_requested()
                    || i.key_pressed(Key::Escape)
                    || i.key_pressed(Key::P)
            }) {
                self.toggle_pip();
                return;
            }
            if ui.input(|i| i.key_pressed(Key::Space)) {
                self.play_pause();
            }
            CentralPanel::default()
                .frame(Frame::NONE.fill(Color32::BLACK))
                .show(ui, |ui| self.video(ui));
        });
    }
    fn extras(&mut self) {
        if let Some(msg) = self
            .extra
            .updates
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.extra.updates = None;
            self.extra.status = msg.clone();
            if msg.ends_with("available") {
                self.notify(format!("Ember {msg} · See Settings"));
            }
        }
        if self.player.is_some() {
            if self.extra.media.is_none() && !self.extra.media_failed {
                self.extra.media = crate::media::Session::new(self.ctx.clone()).ok();
                self.extra.media_failed = self.extra.media.is_none();
            }
            let t = &self.tabs[self.active];
            if let Some(m) = &mut self.extra.media
                && let Ok(Some(paused)) = m.poll(t.title(), t.paused)
                && paused != t.paused
            {
                self.play_pause();
            }
        } else {
            self.extra.media = None;
        }
        if self
            .extra
            .click
            .is_some_and(|t| t.elapsed().as_millis() >= 260)
        {
            self.extra.click = None;
            self.play_pause();
        }
    }
}
