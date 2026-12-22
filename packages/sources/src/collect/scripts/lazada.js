(() => {
  const cards = [...document.querySelectorAll('[data-qa-locator="product-item"]')];
  const readCard = (card) => {
    const link = card.querySelector('a[title]');
    const spans = [...card.querySelectorAll('span')].map((span) => span.textContent.trim());
    return {
      id: card.getAttribute('data-item-id'),
      title: link ? link.getAttribute('title') : null,
      url: link ? new URL(link.getAttribute('href'), window.location.href).href : null,
      price: card.querySelector('.ooOxS') ? card.querySelector('.ooOxS').textContent.trim() : null,
      sold: spans.find((value) => /sold|terjual/i.test(value)) || null,
      reviews: spans.find((value) => /^\(\d+\)$/.test(value)) || null,
      image: card.querySelector('img[type="product"]') ? card.querySelector('img[type="product"]').src : null,
    };
  };
  return cards.map(readCard);
})()
