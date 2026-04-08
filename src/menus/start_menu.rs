use crate::ipc::GameState;
use crate::menus::utils::*;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::StartMenu),
        (clear_menu, spawn_camera2d).chain(),
    );
    app.add_systems(
        EguiPrimaryContextPass,
        spawn_menu.run_if(in_state(GameState::StartMenu)),
    );
}

fn spawn_menu(mut contexts: EguiContexts, mut next_state: ResMut<NextState<GameState>>) -> Result {
    let ctx = contexts.ctx_mut()?;
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            egui::Frame::default().inner_margin(400.).show(ui, |ui| {
                ui.heading(
                    egui::RichText::new("Welcome to POOONG").font(egui::FontId::proportional(40.0)),
                );
            });
            egui::Frame::default().inner_margin(400.).show(ui, |ui| {
                if ui
                    .button(
                        egui::RichText::new("Multiplayer").font(egui::FontId::proportional(30.0)),
                    )
                    .clicked()
                {
                    next_state.set(GameState::MultiplayerMenu);
                };
            });
        });
    });
    Ok(())
}
