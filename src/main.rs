mod expr;
mod ndfa;

fn main() {
    for arg in std::env::args().skip(1) {
        println!("{:?}", expr::parse_expr(&arg));
    }
}
