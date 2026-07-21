use reratui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        canvas::{Canvas, Line as CanvasLine, Points},
        Block, Borders, List, ListItem, Paragraph,
    },
    Frame,
};

use crate::app::{App, Focus, Mode};

const LIST_PERCENT: u16 = 30;
const GRAPH_PERCENT: u16 = 100 - LIST_PERCENT;
const LABEL_Y_OFFSET: f64 = 0.6;
const EDGE_COLOR: Color = Color::DarkGray;

fn panel(title: &str) -> Block<'static> {
    Block::default().title(format!(" {} ", title)).borders(Borders::ALL)
}

fn node_color(degree: usize, is_selected: bool) -> Color {
    if is_selected {
        Color::Yellow
    } else if degree > 4 {
        Color::Red
    } else if degree > 2 {
        Color::Green
    } else if degree > 0 {
        Color::Cyan
    } else {
        Color::Blue
    }
}

fn note_style(i: usize, selected: usize, focused: bool) -> Style {
    let is_selected = i == selected && focused;
    if is_selected {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else if i == selected {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    }
}

pub fn render(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(LIST_PERCENT), Constraint::Percentage(GRAPH_PERCENT)])
        .split(f.area());

    render_list(f, chunks[0], app);
    render_graph(f, chunks[1], app);
    render_status(f, f.area(), app);
}

fn render_list(f: &mut Frame, area: Rect, app: &App) {
    let notes = app.filtered_notes();
    let focused = app.focus == Focus::List;

    let items: Vec<ListItem> = notes
        .iter()
        .enumerate()
        .map(|(i, note)| {
            let degree = app.graph.index_of(&note.name)
                .and_then(|idx| app.graph.adjacency.get(idx))
                .map(|adj| adj.len())
                .unwrap_or(0);

            let prefix = if i == app.selected && focused { "▸ " } else { "  " };
            let style = note_style(i, app.selected, focused);

            ListItem::new(Line::from(vec![
                Span::styled(format!("{}{}", prefix, note.name), style),
                Span::styled(format!(" ({} links)", degree), Style::default().fg(Color::DarkGray)),
            ]))
        })
        .collect();

    f.render_widget(
        List::new(items).block(panel("Notes")),
        area,
    );
}

fn render_graph(f: &mut Frame, area: Rect, app: &App) {
    if app.graph.nodes.is_empty() {
        f.render_widget(panel("Graph"), area);
        return;
    }

    let (x_min, x_max, y_min, y_max) = app.layout.bounds();
    let selected_idx = app.selected_graph_index();

    let canvas = Canvas::default()
        .block(panel("Graph"))
        .x_bounds([x_min, x_max])
        .y_bounds([y_min, y_max])
        .paint(|ctx| {
            for &(i, j) in &app.graph.edges {
                if i >= app.layout.positions.len() || j >= app.layout.positions.len() {
                    continue;
                }
                let p1 = app.layout.positions[i];
                let p2 = app.layout.positions[j];
                ctx.draw(&CanvasLine {
                    x1: p1.0 as f64, y1: p1.1 as f64,
                    x2: p2.0 as f64, y2: p2.1 as f64,
                    color: EDGE_COLOR,
                });
            }

            for (i, &(x, y)) in app.layout.positions.iter().enumerate() {
                let color = node_color(app.graph.adjacency[i].len(), Some(i) == selected_idx);
                ctx.draw(&Points { coords: &[(x as f64, y as f64)], color });
                ctx.print(x as f64, y as f64 + LABEL_Y_OFFSET, app.graph.nodes[i].clone());
            }
        });

    f.render_widget(canvas, area);
}

fn render_status(f: &mut Frame, area: Rect, app: &App) {
    let text = match app.mode {
        Mode::Searching => format!("/{}", app.search),
        _ => {
            let help = if app.focus == Focus::List {
                " arrows: nav | Enter: edit w/ micro | /: search | n: new | Tab: focus | q: quit "
            } else {
                " Tab: focus | q: quit "
            };
            help.to_string()
        }
    };

    let rect = Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1);
    f.render_widget(
        Paragraph::new(Line::from(Span::raw(text))).style(Style::default().bg(Color::Black)),
        rect,
    );
}
