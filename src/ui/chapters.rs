use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, HighlightSpacing, List, ListItem, ListState, Padding, Paragraph,
    Wrap,
};

use super::theme;

pub struct Chapter {
    pub title: &'static str,
    pub summary: &'static str,
    pub overview: &'static str,
    pub commands: &'static [&'static str],
}

pub const CHAPTERS: [Chapter; 8] = [
    Chapter {
        title: "Getting started",
        summary: "install Git, set your name and email",
        overview: "Configure your identity and defaults before recording your first changes.",
        commands: &[
            "git --version",
            "git config --global user.name",
            "git config --global user.email",
        ],
    },
    Chapter {
        title: "The three trees",
        summary: "working directory, staging area, repository",
        overview: "Understand how files move from edits on disk to staged snapshots to commit history.",
        commands: &["git status", "git diff", "git diff --staged"],
    },
    Chapter {
        title: "Your first commit",
        summary: "init, add, status and commit",
        overview: "Create a new repository, stage files selectively, and save clear commit messages.",
        commands: &["git init", "git add", "git status", "git commit"],
    },
    Chapter {
        title: "Branching",
        summary: "create, switch and compare branches",
        overview: "Isolate experiments and features without disturbing the main line of work.",
        commands: &[
            "git branch",
            "git switch",
            "git switch -c",
            "git log --oneline --graph",
        ],
    },
    Chapter {
        title: "Merging",
        summary: "fast-forwards, three-way merges and conflicts",
        overview: "Combine work from separate branches and resolve conflicting edits safely.",
        commands: &["git merge", "git merge --abort", "git status"],
    },
    Chapter {
        title: "Remotes",
        summary: "clone, fetch, pull and push",
        overview: "Sync your local history with a shared repository and collaborate with others.",
        commands: &[
            "git clone",
            "git remote -v",
            "git fetch",
            "git pull",
            "git push",
        ],
    },
    Chapter {
        title: "Undoing changes",
        summary: "restore, reset and revert",
        overview: "Recover from mistakes in your working tree, staging area, or commit history.",
        commands: &[
            "git restore",
            "git restore --staged",
            "git reset",
            "git revert",
        ],
    },
    Chapter {
        title: "Rewriting history",
        summary: "amend, rebase and cherry-pick",
        overview: "Clean up local commits before sharing them with teammates.",
        commands: &["git commit --amend", "git rebase", "git cherry-pick"],
    },
];

pub const CHAPTER_COUNT: usize = CHAPTERS.len();

pub fn draw(frame: &mut Frame, area: Rect, selected: usize) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::border())
        .padding(Padding::new(2, 2, 1, 0))
        .style(theme::panel_background());

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(inner);

    let header = Paragraph::new(vec![
        Line::from("Chapters").style(theme::accent_text()),
        Line::from("A short, hands-on path through Git").style(theme::muted_text()),
    ]);
    frame.render_widget(header, chunks[0]);

    let columns = Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(chunks[1]);

    let selected = selected.min(CHAPTER_COUNT.saturating_sub(1));

    let items: Vec<ListItem> = CHAPTERS
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            let is_selected = index == selected;
            let number_style = if is_selected {
                theme::accent_text()
            } else {
                theme::muted_text()
            };
            let title_style = if is_selected {
                theme::accent_text()
            } else {
                theme::soft_accent_text()
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{:>2}. ", index + 1), number_style),
                Span::styled(chapter.title, title_style),
            ]))
        })
        .collect();

    let list = List::new(items)
        .highlight_style(theme::selected_row())
        .highlight_symbol("▸ ")
        .highlight_spacing(HighlightSpacing::Always);

    let mut list_state = ListState::default().with_selected(Some(selected));
    frame.render_stateful_widget(list, columns[0], &mut list_state);

    let aside = Block::default()
        .borders(Borders::LEFT)
        .border_style(theme::border())
        .padding(Padding::left(2));
    let aside_inner = aside.inner(columns[1]);
    frame.render_widget(aside, columns[1]);

    let chapter = &CHAPTERS[selected];
    let mut preview_lines = vec![
        Line::from(format!("Chapter {} of {}", selected + 1, CHAPTER_COUNT))
            .style(theme::muted_text()),
        Line::from(chapter.title).style(theme::accent_text()),
        Line::from(chapter.summary).style(theme::soft_accent_text()),
        Line::from(""),
        Line::from(chapter.overview).style(theme::text()),
        Line::from(""),
        Line::from("Key commands").style(theme::muted_text()),
    ];

    for command in chapter.commands {
        preview_lines.push(Line::from(vec![
            Span::styled("  • ", theme::accent_text()),
            Span::styled(*command, theme::soft_accent_text()),
        ]));
    }

    let preview = Paragraph::new(preview_lines).wrap(Wrap { trim: true });
    frame.render_widget(preview, aside_inner);

    let footer_text = Paragraph::new(Line::from("↑/↓ select · Enter open · Esc back · q quit"))
        .alignment(Alignment::Center)
        .style(theme::soft_accent_text());
    frame.render_widget(footer_text, chunks[2]);
}

pub fn draw_detail(frame: &mut Frame, area: Rect, index: usize, scroll: u16) {
    let index = index.min(CHAPTER_COUNT.saturating_sub(1));
    let chapter = &CHAPTERS[index];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::border())
        .padding(Padding::new(2, 2, 1, 0))
        .style(theme::panel_background());

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(4),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(inner);

    let header = Paragraph::new(vec![
        Line::from(format!("Chapter {} of {}", index + 1, CHAPTER_COUNT))
            .style(theme::muted_text()),
        Line::from(chapter.title).style(theme::accent_text()),
        Line::from(chapter.summary).style(theme::soft_accent_text()),
    ]);
    frame.render_widget(header, chunks[0]);

    let mut body_lines = vec![
        Line::from(chapter.overview).style(theme::text()),
        Line::from(""),
        Line::from("Commands covered").style(theme::accent_text()),
    ];

    for command in chapter.commands {
        body_lines.push(Line::from(vec![
            Span::styled("  • ", theme::accent_text()),
            Span::styled(*command, theme::soft_accent_text()),
        ]));
    }

    body_lines.push(Line::from(""));
    body_lines.push(
        Line::from("Try these commands in a scratch repository to see how Git behaves.")
            .style(theme::muted_text()),
    );

    let body = Paragraph::new(body_lines)
        .wrap(Wrap { trim: true })
        .scroll((scroll, 0));
    frame.render_widget(body, chunks[1]);

    let footer_text = Paragraph::new(Line::from("↑/↓ scroll · Esc chapters · q quit"))
        .alignment(Alignment::Center)
        .style(theme::soft_accent_text());
    frame.render_widget(footer_text, chunks[2]);
}
