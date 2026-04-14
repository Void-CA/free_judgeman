use crate::{actions::Action, state::GameState};

pub trait Strategy {
    fn decide(&self, state: &GameState) -> Action;
}