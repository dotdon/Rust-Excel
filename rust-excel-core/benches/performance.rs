use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use rust_excel_core::{sheet, CellValue, RangeData, Workbook};

/// Generate test RangeData with the given dimensions.
fn make_data(rows: u32, cols: u32) -> RangeData {
    let mut data_rows = Vec::with_capacity(rows as usize);
    for r in 0..rows {
        let mut row = Vec::with_capacity(cols as usize);
        for c in 0..cols {
            let val = match c % 3 {
                0 => CellValue::Number((r * cols + c) as f64),
                1 => CellValue::String(format!("cell_{}_{}", r, c)),
                _ => CellValue::Boolean(r % 2 == 0),
            };
            row.push(val);
        }
        data_rows.push(row);
    }
    RangeData {
        start_row: 1,
        start_col: 1,
        end_row: rows,
        end_col: cols,
        rows: data_rows,
    }
}

/// Build an umya Workbook populated with the given data.
fn make_umya_workbook(data: &RangeData) -> Workbook {
    let mut wb = Workbook::new();
    let ws = wb.get_sheet_mut("Sheet1").unwrap();
    sheet::write_range(ws, data);
    wb
}

/// Pre-build .xlsx bytes from an umya workbook for read benchmarks.
fn make_xlsx_bytes(data: &RangeData) -> Vec<u8> {
    let wb = make_umya_workbook(data);
    wb.save_to_bytes().unwrap()
}

// ── Write benchmarks ──

fn bench_write(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("write_umya");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let wb = make_umya_workbook(&data);
        group.bench_with_input(BenchmarkId::from_parameter(label), &wb, |b, wb| {
            b.iter(|| wb.save_to_bytes().unwrap());
        });
    }
    group.finish();

    let mut group = c.benchmark_group("write_xlsxwriter");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        group.bench_with_input(BenchmarkId::from_parameter(label), &data, |b, data| {
            b.iter(|| {
                Workbook::create_from_data(vec![("Sheet1".into(), data.clone())]).unwrap();
            });
        });
    }
    group.finish();
}

// ── Read benchmarks ──

fn bench_read(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("read_umya_cellbycell");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let bytes = make_xlsx_bytes(&data);
        group.bench_with_input(BenchmarkId::from_parameter(label), &bytes, |b, bytes| {
            b.iter(|| {
                let wb = Workbook::open_from_bytes(bytes).unwrap();
                let ws = wb.get_sheet("Sheet1").unwrap();
                sheet::read_range(ws, 1, 1, rows, cols);
            });
        });
    }
    group.finish();

    let mut group = c.benchmark_group("read_calamine_bulk");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let bytes = make_xlsx_bytes(&data);
        group.bench_with_input(BenchmarkId::from_parameter(label), &bytes, |b, bytes| {
            b.iter(|| {
                let wb = Workbook::open_from_bytes(bytes).unwrap();
                wb.read_sheet_data("Sheet1").unwrap();
            });
        });
    }
    group.finish();
}

// ── Direct calamine read (no umya involved) ──

fn bench_read_calamine_direct(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("read_calamine_direct");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let bytes = make_xlsx_bytes(&data);
        group.bench_with_input(BenchmarkId::from_parameter(label), &bytes, |b, bytes| {
            b.iter(|| {
                Workbook::read_data_from_bytes(bytes, "Sheet1").unwrap();
            });
        });
    }
    group.finish();
}

// ── Cached read (simulates upload → read flow) ──

fn bench_read_cached(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("read_cached_calamine");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let bytes = make_xlsx_bytes(&data);
        // Open with cache (simulates upload)
        let wb = Workbook::open_from_bytes_cached(bytes).unwrap();
        group.bench_with_input(BenchmarkId::from_parameter(label), &wb, |b, wb| {
            b.iter(|| {
                wb.read_sheet_data("Sheet1").unwrap();
            });
        });
    }
    group.finish();
}

// ── Fast write (rust_xlsxwriter from umya model) ──

fn bench_write_fast(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("write_fast");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let wb = make_umya_workbook(&data);
        group.bench_with_input(BenchmarkId::from_parameter(label), &wb, |b, wb| {
            b.iter(|| wb.save_to_bytes_fast().unwrap());
        });
    }
    group.finish();
}

// ── Open/parse benchmarks ──

fn bench_open(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("open_umya");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        let bytes = make_xlsx_bytes(&data);
        group.bench_with_input(BenchmarkId::from_parameter(label), &bytes, |b, bytes| {
            b.iter(|| {
                Workbook::open_from_bytes(bytes).unwrap();
            });
        });
    }
    group.finish();
}

// ── Round-trip benchmarks ──

fn bench_round_trip(c: &mut Criterion) {
    let sizes: Vec<(u32, u32, &str)> = vec![(100, 10, "1k"), (1000, 10, "10k"), (5000, 10, "50k")];

    let mut group = c.benchmark_group("round_trip");
    for &(rows, cols, label) in &sizes {
        let data = make_data(rows, cols);
        group.bench_with_input(BenchmarkId::from_parameter(label), &data, |b, data| {
            b.iter(|| {
                // Write with rust_xlsxwriter
                let bytes =
                    Workbook::create_from_data(vec![("Sheet1".into(), data.clone())]).unwrap();
                // Open with umya
                let wb = Workbook::open_from_bytes(&bytes).unwrap();
                // Read with calamine
                wb.read_sheet_data("Sheet1").unwrap();
            });
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_write,
    bench_write_fast,
    bench_read,
    bench_read_calamine_direct,
    bench_read_cached,
    bench_open,
    bench_round_trip
);
criterion_main!(benches);
