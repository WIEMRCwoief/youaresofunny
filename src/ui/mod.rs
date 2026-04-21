use bevy::prelude::*;
use bevy::ui::UiRect;

pub struct Theme {
    pub background: Color,
    pub accent: Color,
    pub text: Color,
    pub button_normal: Color,
    pub button_hover: Color,
}

impl Theme {
    pub fn default() -> Self {
        Self {
            background: Color::rgb(0.10, 0.10, 0.18),
            accent: Color::rgb(1.0, 0.84, 0.0),
            text: Color::WHITE,
            button_normal: Color::rgb(0.2, 0.2, 0.3),
            button_hover: Color::rgb(0.3, 0.3, 0.4),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, States)]
pub enum GameState {
    MainMenu,
    Playing,
    Pause,
}

#[derive(Component)]
pub struct MenuButton {
    pub action: MenuAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuAction {
    Play,
    Quit,
    Resume,
    QuitToMenu,
}

#[derive(Resource)]
pub struct UiTheme(pub Theme);
