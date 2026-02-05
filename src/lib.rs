use yew::prelude::*;
use rand::Rng;
use std::cmp::Ordering;

pub enum Msg {
    UpdateInput(String),
    SubmitGuess,
    NewGame,
}

pub struct App {
    secret_number: u32,
    guess_input: String,
    message: String,
    attempts: u32,
    game_won: bool,
}

impl Component for App {
    type Message = Msg;
    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            secret_number: rand::thread_rng().gen_range(1..=100),
            guess_input: String::new(),
            message: String::from("I'm thinking of a number between 1 and 100!"),
            attempts: 0,
            game_won: false,
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::UpdateInput(value) => {
                self.guess_input = value;
                false
            }
            Msg::SubmitGuess => {
                if self.game_won {
                    return false;
                }

                let guess: u32 = match self.guess_input.trim().parse() {
                    Ok(num) if num >= 1 && num <= 100 => num,
                    _ => {
                        self.message = String::from("Please enter a valid number between 1 and 100!");
                        return true;
                    }
                };

                self.attempts += 1;

                match guess.cmp(&self.secret_number) {
                    Ordering::Less => {
                        self.message = format!("Too small! Attempt {}", self.attempts);
                    }
                    Ordering::Greater => {
                        self.message = format!("Too big! Attempt {}", self.attempts);
                    }
                    Ordering::Equal => {
                        self.message = format!("🎉 You win! You guessed it in {} attempts!", self.attempts);
                        self.game_won = true;
                    }
                }

                self.guess_input.clear();
                true
            }
            Msg::NewGame => {
                self.secret_number = rand::thread_rng().gen_range(1..=100);
                self.guess_input.clear();
                self.message = String::from("I'm thinking of a number between 1 and 100!");
                self.attempts = 0;
                self.game_won = false;
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let on_input = ctx.link().callback(|e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            Msg::UpdateInput(input.value())
        });

        let on_submit = ctx.link().callback(|e: SubmitEvent| {
            e.prevent_default();
            Msg::SubmitGuess
        });

        let on_new_game = ctx.link().callback(|_| Msg::NewGame);

        html! {
            <div class="container">
                <h1>{"🎲 Number Guessing Game"}</h1>
                <div class="game-box">
                    <p class="message">{&self.message}</p>

                    if !self.game_won {
                        <form onsubmit={on_submit}>
                            <input
                                type="number"
                                placeholder="Enter your guess..."
                                value={self.guess_input.clone()}
                                oninput={on_input}
                                min="1"
                                max="100"
                                class="input"
                            />
                            <button type="submit" class="button">{"Guess"}</button>
                        </form>
                    } else {
                        <button onclick={on_new_game} class="button new-game">{"Play Again"}</button>
                    }

                    if self.attempts > 0 && !self.game_won {
                        <p class="attempts">{format!("Attempts: {}", self.attempts)}</p>
                    }
                </div>
            </div>
        }
    }
}
