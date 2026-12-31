use super::*;

fn steps(motion: &mut Motion, pointing: Pointing) -> [i32; 4] {
    motion.advance(&pointing).map(|(_, steps)| steps)
}

#[test]
fn small_movements_add_up() {
    let mut motion = Motion::default();
    let pointing = Pointing {
        x: 0.4,
        y: -0.6,
        ..Pointing::default()
    };
    let all = [(); 3].map(|()| steps(&mut motion, pointing));
    assert_eq!(all.map(|[x, ..]| x), [0, 0, 1]);
    assert_eq!(all.map(|[_, y, ..]| y), [0, -1, 0]);
}

#[test]
fn the_wheel_also_counts_whole_notches() {
    let mut motion = Motion::default();
    let pointing = Pointing {
        scroll: 0.5,
        ..Pointing::default()
    };
    let all = [(); 4].map(|()| steps(&mut motion, pointing));
    assert_eq!(all.map(|[_, _, notches, _]| notches), [0, 1, 0, 1]);
    assert_eq!(all.map(|[.., parts]| parts), [60; 4]);
}

/// Needs access to /dev/uinput.
#[test]
#[ignore]
fn the_kernel_creates_a_mouse() {
    let mut mouse = VirtualMouse::new().unwrap();
    let folder = mouse.device.get_syspath().unwrap();
    let read = |file: &str| {
        let text = std::fs::read_to_string(folder.join(file)).unwrap();
        text.split_whitespace().next().unwrap().to_string()
    };
    // Only the kernel and the desktop may read what a mouse does.
    assert_eq!(read("name"), "padguin");
    let axes = AXES.iter().fold(0, |all, axis| all | 1 << axis.0);
    assert_eq!(read("capabilities/rel"), format!("{axes:x}"));
    let first = KeyCode::BTN_LEFT.0 % 64;
    assert_eq!(
        read("capabilities/key"),
        format!("{:x}", 0b11111u64 << first)
    );
    mouse.update(&Pointing::default()).unwrap();
}
