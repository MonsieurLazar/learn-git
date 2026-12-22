pub mod chapters;
mod home;
mod logo;
mod status_bar;
pub mod theme;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Block;

use crate::app::{App, Screen};

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    frame.render_widget(Block::default().style(theme::app_background()), area);

    let chunks = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).split(area);

    match app.screen {
        Screen::Home => home::draw(frame, chunks[0]),
        Screen::Chapters => chapters::draw(frame, chunks[0], app.selected_chapter),
        Screen::Chapter(index) => {
            chapters::draw_detail(frame, chunks[0], index, app.chapter_scroll)
        }
    }
    status_bar::draw(frame, chunks[1], &app.state);
}
