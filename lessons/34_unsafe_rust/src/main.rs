use unsafe_rust::{FixedRing, rustvault_ffi_add, split_at_mut_safe, zeroed_copy};

fn main() {
    println!("== Lesson 34: Unsafe Rust & Safe Abstractions ==");

    let mut nums = [10, 20, 30, 40];
    if let Some((left, right)) = split_at_mut_safe(&mut nums, 2) {
        left[0] += 1;
        right[1] += 2;
    }
    println!("split_at_mut_safe -> {nums:?}");

    let mut ring = FixedRing::with_capacity(2).expect("cap");
    let _ = ring.push("first");
    let _ = ring.push("second");
    println!("FixedRing pop 1   -> {:?}", ring.pop());
    println!("FixedRing pop 2   -> {:?}", ring.pop());

    let z: u64 = zeroed_copy();
    println!("ZeroSafe u64      -> {z}");
    println!("extern \"C\" add    -> {}", rustvault_ffi_add(19, 23));
}
