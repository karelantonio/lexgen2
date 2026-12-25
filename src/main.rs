mod dfa;
mod expr;
mod ndfa;

fn main() {
    for arg in std::env::args().skip(1) {
        let ex = match expr::parse_expr(&arg) {
            Ok(ex) => ex,
            Err(err) => {
                eprintln!("Error: {err}");
                continue;
            }
        };

        let machine = ex.to_ndfa();
        println!("NDFA Machine:\n{}", machine.repr());
        let machine = machine.to_dfa();
        println!("Machine:\n{}", machine.repr());
    }
}
