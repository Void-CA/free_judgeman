use crate::actions::Action;

pub struct GameState {
    pub round: usize,
    pub turn: usize,
    pub momentum: f32,        // ventaja percibida (-1 a 1)
    pub pressure: f32,        // presión sobre el rival
    pub last_action: Option<Action>,
}