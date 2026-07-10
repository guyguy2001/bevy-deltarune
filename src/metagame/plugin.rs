use bevy::prelude::*;

use crate::{
    bullet_hell::{CurrentLevelConfig, LevelConfig, LevelFinishedEvent},
    ui::level_transition::{EnterLevelTransitionEvent, FinishedLevelTransitionEvent, ShopType},
    AppState,
};

use super::ui;

pub struct MetagamePlugin;

impl Plugin for MetagamePlugin {
    fn build(&self, app: &mut App) {
        app
        // .add_event::<StartGameEvent>()
            .insert_resource(MetagameProgression {
                levels: Vec::from(GAME_STEPS),
                current_step_index: 0,
                current_level: 0,
            })
            .add_systems(Startup, ui::spawn_menu)
            .add_observer(start_game)
            .add_observer(on_level_finished)
            .add_observer(on_finished_level_transition)
            .add_systems(Update, ui::update_text_on_level_transition);
    }
}

#[derive(Event)]
pub struct StartGameEvent;

#[derive(Clone)] // TODO - should this be clone?
pub enum GameStep {
    Level(LevelConfig),
    AbilityShop,
    UpgradeShop,
}

const GAME_STEPS: [GameStep; 6] = [
    GameStep::Level(LevelConfig::from_seconds_duration(15)),
    GameStep::AbilityShop,
    GameStep::Level(LevelConfig::from_seconds_duration(10)),
    GameStep::Level(LevelConfig::from_seconds_duration(10)),
    GameStep::UpgradeShop,
    GameStep::Level(LevelConfig::from_seconds_duration(30)),
];

#[derive(Resource)]
pub struct MetagameProgression {
    levels: Vec<GameStep>,
    pub current_step_index: usize,

    pub current_level: usize,
}

impl MetagameProgression {
    pub fn iter_levels(&self) -> impl Iterator<Item = &GameStep> {
        self.levels.iter()
    }
}

fn start_game(
    _: On<StartGameEvent>,
    progression: ResMut<MetagameProgression>,
    next_state: ResMut<NextState<AppState>>,
    current_level_config: ResMut<CurrentLevelConfig>,
    commands: Commands,
) {
    apply_current_step(
        progression,
        next_state,
        current_level_config,
        commands,
    );
}

fn on_level_finished(
    _: On<LevelFinishedEvent>,
    progression: ResMut<MetagameProgression>,
    next_state: ResMut<NextState<AppState>>,
    current_level_config: ResMut<CurrentLevelConfig>,
    commands: Commands,
) {
    advance_to_next_step(
        progression,
        next_state,
        current_level_config,
        commands,
    );
}

fn on_finished_level_transition(
    _: On<FinishedLevelTransitionEvent>,
    progression: ResMut<MetagameProgression>,
    next_state: ResMut<NextState<AppState>>,
    current_level_config: ResMut<CurrentLevelConfig>,
    commands: Commands,
) {
    advance_to_next_step(
        progression,
        next_state,
        current_level_config,
        commands,
    );
}

fn apply_current_step(
    mut progression: ResMut<MetagameProgression>,
    mut next_state: ResMut<NextState<AppState>>,
    mut current_level_config: ResMut<CurrentLevelConfig>,
    mut commands: Commands,
) {
    match &progression.levels[progression.current_step_index] {
        // This match is duplicated with `on_finished_step`!
        GameStep::Level(level_config) => {
            current_level_config.0 = level_config.clone();
            next_state.set(AppState::Defending);

            progression.current_level += 1;
        }
        GameStep::AbilityShop => {
            // TODO: Here I'm using an event and let the triggered function change the state,
            // as opposed to GameStep::Level, where I change the state here.
            // Which is better?
            commands.trigger(EnterLevelTransitionEvent {
                shop_type: ShopType::Abilities,
            });
        }
        GameStep::UpgradeShop => {
            commands.trigger(EnterLevelTransitionEvent {
                shop_type: ShopType::Upgrades,
            });
        }
    }
}

fn advance_to_next_step(
    mut progression: ResMut<MetagameProgression>,
    mut next_state: ResMut<NextState<AppState>>,
    current_level_config: ResMut<CurrentLevelConfig>,
    commands: Commands,
) {
    if progression.current_step_index == progression.levels.len() - 1 {
        println!("You win!");
        next_state.set(AppState::Victory);
        return;
    }

    progression.current_step_index += 1;
    println!("Transitioned to step {}", progression.current_step_index);

    apply_current_step(
        progression,
        next_state,
        current_level_config,
        commands,
    );
}
