use crossterm::event::{
    self, Event,
    KeyCode::{Char, Enter, Left, Right},
    KeyEventKind,
};
use p1::{
    app::App,
    error::Error,
    model::{cell::Cell, rule::Rule},
};
use ratatui::{
    DefaultTerminal,
    backend::FromCrossterm,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
};

pub fn run_tui<C: Cell, R: Rule<C>>(app: &mut App<C, R>) -> Result<(), Error> {
    let mut terminal = ratatui::try_init()?;
    let result = event_loop(&mut terminal, app);
    ratatui::restore();
    result
}

pub fn event_loop<C: Cell, R: Rule<C>>(
    terminal: &mut DefaultTerminal,
    app: &mut App<C, R>,
) -> Result<(), Error> {
    while !app.end {
        let text = grid_to_text(app)?;
        let status = status_line(app);
        terminal.draw(|frame| {
            let [grid_area, status_area] =
                Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
            frame.render_widget(Paragraph::new(text), grid_area);
            frame.render_widget(Paragraph::new(status), status_area);
        })?;

        if event::poll(app.delay())? {
            let e = event::read()?;
            if let Event::Key(key) = e
                && key.kind == KeyEventKind::Press
            {
                match key.code {
                    Char('q') => app.end = true,
                    Char(' ') => app.pause(),
                    Enter => app.step(),
                    Right => app.faster(),
                    Left => app.slower(),
                    Char('w') => app.cursor_move(0, -1),
                    Char('s') => app.cursor_move(0, 1),
                    Char('a') => app.cursor_move(-1, 0),
                    Char('d') => app.cursor_move(1, 0),
                    Char('e') => app.switch_cell()?,
                    _ => {}
                }
            }
        } else {
            if !app.paused() {
                app.step();
            }
        }
    }
    Ok(())
}

pub fn grid_to_text<C: Cell, R: Rule<C>>(app: &App<C, R>) -> Result<Text<'static>, Error> {
    let grid = app.sim.grid();
    let pos = app.cursor;
    let mut v = Vec::<Line>::new();
    for y in 0..grid.height {
        let mut v_temp = Vec::<Span>::new();
        for x in 0..grid.width {
            let styled = grid.read_cell(x, y)?.get_colored_char();
            let mut style = Style::from_crossterm(*styled.style());
            if (x, y) == pos {
                style = style.add_modifier(Modifier::REVERSED);
            }
            v_temp.push(Span::styled(styled.content().to_string(), style));
        }
        v.push(Line::from(v_temp));
    }
    Ok(Text::from(v))
}

fn status_line<C: Cell, R: Rule<C>>(app: &App<C, R>) -> Line<'static> {
    let state = if app.paused() {
        Span::styled(
            " PAUZA ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " DZIAŁA ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    };

    Line::from(vec![
        state,
        Span::raw(format!(
            " pokolenie: {} | tempo: x{:.2} ({} ms) ",
            app.sim.epochs(),
            app.speed_factor(),
            app.delay().as_millis()
        )),
        Span::styled(
            "| spacja pauza · enter krok · ←/→ tempo · wasd kursor · e zmień · q wyjście",
            Style::default().fg(Color::DarkGray),
        ),
    ])
}
