#[repr(C)]
struct Mixed {
    a: u8,
    b: i32,
    c: u8,
    d: f64,
    e: i16,
}

#[repr(C, packed)]
struct PackedMixed {
    a: u8,
    b: i32,
    c: u8,
    d: f64,
    e: i16,
}

fn main() {
    println!("Mixed size: {}", size_of::<Mixed>());
    println!("PackedMixed size: {}", size_of::<PackedMixed>());

    println!();

    let (a, b, c, d, e) = (1u8, 2i32, 3u8, 4.0f64, 5i16);

    let mixed = Mixed { a, b, c, d, e };

    let packed_mixed = PackedMixed { a, b, c, d, e };

    println!("Mixed d field addr: {:?}", std::ptr::addr_of!(mixed.d));
    println!(
        "PackedMixed d field addr: {:?}",
        std::ptr::addr_of!(packed_mixed.d)
    );

    let reference = &packed_mixed.d;
}
