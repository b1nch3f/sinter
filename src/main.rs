mod rng;

fn main() {
    let mut rng = rng::Rng::new(42);
    println!("{}", rng.random());
    println!("{}", rng.random());
    println!("{}", rng.random());
}
