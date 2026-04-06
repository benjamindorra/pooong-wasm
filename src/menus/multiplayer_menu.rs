use crate::ipc::*;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use rand::distr::{Alphanumeric, SampleString};

pub fn plugin(app: &mut App) {
    let text = Alphanumeric.sample_string(&mut rand::rng(), 10);
    app.insert_resource(SessionId(text));
    app.add_systems(
        EguiPrimaryContextPass,
        spawn_multiplayer_menu.run_if(in_state(GameState::MultiplayerMenu)),
    );
}

fn spawn_multiplayer_menu(
    mut contexts: EguiContexts,
    mut session_id: ResMut<SessionId>,
    mut next_state: ResMut<NextState<GameState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            egui::Frame::default()
                .inner_margin(800.)
                .outer_margin(800.)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Game id: ").font(egui::FontId::proportional(30.)),
                    );
                    ui.text_edit_singleline(&mut session_id.0);
                    if ui
                        .button(egui::RichText::new("🗐").font(egui::FontId::proportional(30.)))
                        .clicked()
                    {
                        ctx.copy_text(session_id.0.clone());
                    };
                    if ui
                        .button(egui::RichText::new("⮊").font(egui::FontId::proportional(30.)))
                        .clicked()
                    {
                        next_state.set(GameState::ConnectingMenu);
                    };
                });
        });
    });
    Ok(())
}
