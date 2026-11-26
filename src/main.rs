mod app;

use app::App;

fn main() {
    println!("Hello, world!");
    let mut app = App::new(&String::from("test_simulation_state/latticeSquare"));
    app.main_loop();
}
