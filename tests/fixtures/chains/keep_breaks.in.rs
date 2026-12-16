fn f() {
    let x = items.iter()
            .filter(|i| i.ok).map(f)

        .collect::<Vec<_>>();
}
