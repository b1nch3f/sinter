mod rng;

fn main() {
    let seed = rng::prng(42);
    println!("seed: {seed}");
}
