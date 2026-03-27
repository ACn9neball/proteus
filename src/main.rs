use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode},
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Padding},
};
use ratatui_textarea::TextArea;
use rusqlite::Connection;
use std::io::{self, Write};

mod database;

struct State {
    page: i64,
}

#[derive(Debug)]
struct Accounts {
    id: i64,
    username: String,
    password: String,
}

#[derive(Debug)]
struct Passwords {
    id: i64,
    address: String,
    username: String,
    password: String,
    unique_id: i64,
}

fn main() -> color_eyre::Result<()> {
    let mut enter: bool = false;
    let mut state = State { page: 1 };
    let mut _id = 0;
    let path = "database.db";
    database::db_setup(path).expect("!Create");

    print!("Use Existing account?(Y/n): ");
    let value = input().to_uppercase();
    print!("Enter Username: ");
    let username: String = input();
    print!("Enter Password: ");
    let password: String = input();

    if value == "Y" {
        let c = Connection::open("database.db")?;
        let mut accounts = c.prepare("SELECT * FROM accounts")?;
        let account_iter = accounts.query_map([], |row| {
            Ok(Accounts {
                id: row.get(0)?,
                username: row.get(1)?,
                password: row.get(2)?,
            })
        })?;
        let mut a_found: bool = false;
        for account in account_iter {
            let a = account.unwrap();
            if a.username == username {
                let dec_password: String = decrypt(a.password);
                println!("Account Found!");
                a_found = true;
                if dec_password == password {
                    enter = true;
                    _id = a.id;
                } else {
                    println!("Password Incorrect")
                }
                break;
            }
        }
        if !a_found {
            println!("Account Does not Exist");
        }
    } else if value == "N" {
        let c = Connection::open("database.db")?;
        let account = Accounts {
            id: 0,
            username: username,
            password: password,
        };
        let mut accounts = c.prepare("SELECT * FROM accounts")?;
        let account_iter = accounts.query_map([], |row| {
            Ok(Accounts {
                id: row.get(0)?,
                username: row.get(1)?,
                password: row.get(2)?,
            })
        })?;
        let mut a_found: bool = false;
        for acc in account_iter {
            let a = acc.unwrap();
            if a.username == account.username {
                a_found = true;
            }
        }
        if !a_found {
            if account.password.len() > 5 {
                c.execute(
                    "INSERT INTO accounts (username, password) VALUES (?1, ?2)",
                    (&account.username, encrypt(account.password)),
                )?;
                println!("New Account Created!. In order to use account start program.");
            } else {
                println!("Password is less than 5 characters!");
            }
        } else {
            println!("Account already exists. Can't use that username.")
        }
    }

    color_eyre::install()?;
    if enter {
        let mut edt_address = TextArea::default();
        let mut edt_username = TextArea::default();
        let mut edt_password = TextArea::default();
        let mut edt_pass_conf = TextArea::default();
        let mut add_switch: usize = 0;
        let c = Connection::open("database.db")?;
        let mut passwords = c.prepare("SELECT * FROM passwords WHERE unique_id = ?1")?;
        let passwords_iter = passwords.query_map([_id], |row| {
            Ok(Passwords {
                id: row.get(0)?,
                address: row.get(1)?,
                username: row.get(2)?,
                password: row.get(3)?,
                unique_id: row.get(4)?,
            })
        })?;
        let mut results = Vec::new();
        for pass in passwords_iter {
            results.push(pass?);
        }

        let mut list_state = ListState::default();
        list_state.select(Some(0));

        ratatui::run(|terminal| {
            loop {
                match state.page {
                    1 => {
                        terminal.draw(|frame| {
                            render(frame, &results, &mut list_state);
                        })?;
                        if let Event::Key(key) = event::read()? {
                            match key.code {
                                KeyCode::Esc => break Ok(()),
                                KeyCode::Char('p') => {
                                    let i = list_state.selected().unwrap_or(0);
                                    if i > 0 {
                                        list_state.select(Some(i - 1));
                                    }
                                }
                                KeyCode::Char('n') => {
                                    let i = list_state.selected().unwrap_or(0);
                                    if i < results.len() {
                                        list_state.select(Some(i + 1));
                                    }
                                }
                                KeyCode::Enter => {
                                    if list_state.selected() == Some(results.len()) {
                                        state.page = 2;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    2 => {
                        terminal.draw(|frame| {
                            render_add(
                                frame,
                                &mut edt_address,
                                &mut edt_username,
                                &mut edt_password,
                                &mut edt_pass_conf,
                            )
                        })?;

                        if let Event::Key(key) = event::read()? {
                            match key.code {
                                KeyCode::Esc => break Ok(()),
                                KeyCode::Tab => {
                                    if add_switch != 3 {
                                        add_switch += 1;
                                    } else {
                                        add_switch = 0;
                                    }
                                    continue;
                                }
                                KeyCode::Enter => {
                                    let address_text: String = edt_address.lines().join("\n");
                                    let username_text: String = edt_username.lines().join("\n");
                                    let password_text: String = edt_password.lines().join("\n");
                                    let conf_pass_text: String = edt_pass_conf.lines().join("\n");

                                    if address_text.len() > 3
                                        && username_text.len() > 3
                                        && password_text.len() > 5
                                        && conf_pass_text.len() > 5
                                    {
                                        if password_text == conf_pass_text {
                                            c.execute(
                                                "INSERT INTO passwords (address, username, password, unique_id) VALUES (?1, ?2, ?3, ?4)",
                                                (address_text, username_text, encrypt(password_text), _id),
                                            )?;
                                        }

                                        state.page = 1;
                                    } else {
                                    }
                                }
                                _ => match add_switch {
                                    0 => {
                                        edt_address.input(key);
                                    }
                                    1 => {
                                        edt_username.input(key);
                                    }
                                    2 => {
                                        edt_password.input(key);
                                    }
                                    3 => {
                                        edt_pass_conf.input(key);
                                    }
                                    _ => {}
                                },
                            }
                        }
                    }
                    3 => {}
                    _ => {}
                }
            }
        })
    } else {
        Ok(())
    }
}

fn render(frame: &mut Frame, query: &Vec<Passwords>, state: &mut ListState) {
    let area = frame.area();
    let block = Block::default()
        .padding(Padding::horizontal(1))
        .style(Style::default().fg(Color::Reset));

    let mut items: Vec<ListItem> = query
        .iter()
        .map(|acc| ListItem::new(format!("ID: {} | User: {}", acc.address, acc.username,)))
        .collect();

    items.push(ListItem::new("Manually Add Account"));

    let list = List::new(items)
        .block(Block::bordered().title("Accounts"))
        .highlight_style(Style::new().reversed());

    frame.render_stateful_widget(list.block(block), area, state);
}

fn render_add(
    frame: &mut Frame,
    edt_address: &mut TextArea,
    edt_username: &mut TextArea,
    edt_password: &mut TextArea,
    edt_pass_conf: &mut TextArea,
) {
    let area = frame.area();
    let user = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .split(area);

    edt_address.set_block(Block::default().borders(Borders::ALL).title(" Address "));
    edt_username.set_block(Block::default().borders(Borders::ALL).title(" Username "));
    edt_password.set_block(Block::default().borders(Borders::ALL).title(" Password "));
    edt_pass_conf.set_block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Password Confermation"),
    );
    edt_pass_conf.set_mask_char('•');
    edt_password.set_mask_char('•');

    frame.render_widget(edt_address.widget(), user[0]);
    frame.render_widget(edt_username.widget(), user[1]);
    frame.render_widget(edt_password.widget(), user[2]);
    frame.render_widget(edt_pass_conf.widget(), user[3]);
}

fn render_enter(frame: &mut Frame) {}

fn render_log_in(frame: &mut Frame, edt_username: &mut TextArea, edt_password: &mut TextArea) {}

fn encrypt(password: String) -> String {
    password
        .chars()
        .map(|c| {
            let shifted = std::char::from_u32(c as u32 + 1).unwrap_or(c);
            shifted
        })
        .collect()
}

fn decrypt(password: String) -> String {
    password
        .chars()
        .map(|c| {
            let shifted = std::char::from_u32(c as u32 - 1).unwrap_or(c);
            shifted
        })
        .collect()
}

fn input() -> String {
    io::stdout().flush().unwrap();
    let mut value: String = String::new();
    io::stdin().read_line(&mut value).expect("Failed");
    return value.trim().to_string();
}
