use windows::{
    Foundation::TypedEventHandler,
    Media::{
        MediaPlaybackStatus, MediaPlaybackType, Playback::MediaPlayer,
        SystemMediaTransportControls as Controls, SystemMediaTransportControlsButton as Button,
        SystemMediaTransportControlsButtonPressedEventArgs as Args,
    },
    core::Result,
};
pub struct Session {
    _player: MediaPlayer,
    controls: Controls,
    token: i64,
    rx: std::sync::mpsc::Receiver<Button>,
    state: Option<(String, bool)>,
}
impl Session {
    pub fn new(ctx: eframe::egui::Context) -> Result<Self> {
        let player = MediaPlayer::new()?;
        player.CommandManager()?.SetIsEnabled(false)?;
        let c = player.SystemMediaTransportControls()?;
        c.SetIsPlayEnabled(true)?;
        c.SetIsPauseEnabled(true)?;
        c.SetIsEnabled(true)?;
        let (tx, rx) = std::sync::mpsc::channel();
        let token = c.ButtonPressed(&TypedEventHandler::<Controls, Args>::new(move |_, a| {
            if let Some(a) = a.as_ref() {
                let _ = tx.send(a.Button()?);
                ctx.request_repaint();
            }
            Ok(())
        }))?;
        Ok(Self {
            _player: player,
            controls: c,
            rx,
            token,
            state: None,
        })
    }
    pub fn poll(&mut self, title: &str, paused: bool) -> Result<Option<bool>> {
        if self
            .state
            .as_ref()
            .is_none_or(|(t, p)| t != title || *p != paused)
        {
            let d = self.controls.DisplayUpdater()?;
            d.SetType(MediaPlaybackType::Video)?;
            d.VideoProperties()?.SetTitle(&title.into())?;
            d.Update()?;
            self.controls.SetPlaybackStatus(if paused {
                MediaPlaybackStatus::Paused
            } else {
                MediaPlaybackStatus::Playing
            })?;
            self.state = Some((title.into(), paused));
        }
        Ok(match self.rx.try_iter().last() {
            Some(Button::Play) => Some(false),
            Some(Button::Pause) => Some(true),
            _ => None,
        })
    }
}
#[test]
#[ignore = "requires Windows media session support"]
fn media_controls() -> Result<()> {
    let mut session = Session::new(Default::default())?;
    session.poll("Ember test", true)?;
    assert!(
        session.controls.IsEnabled()?
            && session.controls.IsPlayEnabled()?
            && session.controls.IsPauseEnabled()?
    );
    assert_eq!(
        session.controls.PlaybackStatus()?,
        MediaPlaybackStatus::Paused
    );
    Ok(())
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.controls.RemoveButtonPressed(self.token);
        let _ = self.controls.SetIsEnabled(false);
    }
}
