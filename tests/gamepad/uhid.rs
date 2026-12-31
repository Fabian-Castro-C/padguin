use super::*;

#[derive(Default)]
struct Echo(Vec<u8>);

impl Firmware for Echo {
    fn feature(&self, id: u8) -> Option<Vec<u8>> {
        (id == 5).then(|| vec![5, 1, 2])
    }

    fn output(&mut self, report: &[u8]) -> Option<Vec<u8>> {
        self.0 = report.to_vec();
        report.starts_with(&[2]).then(|| vec![9, 9])
    }
}

fn event(kind: u32, data: &[u8]) -> Vec<u8> {
    let mut event = [&kind.to_ne_bytes()[..], data].concat();
    event.resize(EVENT_SIZE, 0);
    event
}

#[test]
fn answers_feature_requests() {
    let mut echo = Echo::default();
    let known = answer(&event(GET_REPORT, &[9, 0, 0, 0, 5, 0]), &mut echo);
    assert_eq!(known, [[10, 0, 0, 0, 9, 0, 0, 0, 0, 0, 3, 0, 5, 1, 2]]);
    let unknown = answer(&event(GET_REPORT, &[9, 0, 0, 0, 6, 0]), &mut echo);
    assert_eq!(unknown, [[10, 0, 0, 0, 9, 0, 0, 0, 5, 0, 0, 0]]);
}

#[test]
fn receives_reports_both_ways() {
    let mut echo = Echo::default();
    let mut output = vec![2, 7, 7];
    output.resize(DATA_MAX, 0);
    output.extend([3, 0, 1]);
    let input = vec![12, 0, 0, 0, 2, 0, 9, 9];
    let replies = answer(&event(OUTPUT, &output), &mut echo);
    assert_eq!(replies, std::slice::from_ref(&input));
    assert_eq!(echo.0, [2, 7, 7]);

    let set = event(SET_REPORT, &[9, 0, 0, 0, 2, 1, 2, 0, 2, 8]);
    let done = vec![14, 0, 0, 0, 9, 0, 0, 0, 0, 0];
    assert_eq!(answer(&set, &mut echo), [done, input]);
    assert_eq!(echo.0, [2, 8]);
}

#[test]
fn the_descriptor_comes_last() {
    let event = create_event(&Identity {
        name: "Test",
        vendor: 1,
        product: 2,
        version: 3,
        descriptor: &[0xAA, 0xBB],
    });
    assert_eq!(event.len(), EVENT_SIZE - DATA_MAX + 2);
    assert_eq!(event[4..9], *b"Test\0");
    assert_eq!(event[260..264], [2, 0, 3, 0]);
    assert_eq!(event[280..], [0xAA, 0xBB]);
}
