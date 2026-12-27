(variants, stock) => {
    const sizes = (variants || []).map((size) => {
      const known = stock ? stock.get(size.id) : size.available;
      return { price: Number(size.price), text: String(size.price ?? ''), isOpen: known !== false };
    });
    const open = sizes.filter((size) => size.isOpen);
    const paid = sizes.filter((size) => size.price > 0);
    const openPaid = paid.filter((size) => size.isOpen);
    const shown = (openPaid.length > 0 ? openPaid : paid).sort((one, two) => one.price - two.price);
    const lowest = paid.sort((one, two) => one.price - two.price)[0];
    const first = shown[0] || sizes[0];
    return {
      price: first ? first.text || null : null,
      lowest_price: lowest ? lowest.text : null,
      is_sold_out: sizes.length > 0 && open.length === 0,
      has_more_prices: new Set(shown.map((size) => size.price)).size > 1,
    };
  }
