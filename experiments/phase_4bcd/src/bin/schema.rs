use calamine::{open_workbook_auto, Reader};
fn main() -> anyhow::Result<()> {
    for p in std::env::args().skip(1) {
        let mut book = open_workbook_auto(&p)?;
        for (s, t) in book.worksheets() {
            println!("{} / {} {:?} {:?}", p, s, t.start(), t.get_size());
            for (i, r) in t.rows().take(8).enumerate() {
                let h: Vec<_> = r
                    .iter()
                    .take(20)
                    .enumerate()
                    .filter_map(|(j, c)| {
                        if let calamine::Data::String(x) = c {
                            Some(format!("{j}={}", x.chars().take(60).collect::<String>()))
                        } else {
                            None
                        }
                    })
                    .collect();
                if !h.is_empty() {
                    println!("{i} {}", h.join(" "))
                }
            }
        }
    }
    Ok(())
}
