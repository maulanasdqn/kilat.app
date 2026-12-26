const MAX_SIDE = 1600;
const MAX_BYTES = 900000;
const field = document.getElementById(id);
const file = field?.files?.[0];
if (!file) return ['', 'Choose a picture.'];
try {
  const picture = await createImageBitmap(file);
  let side = MAX_SIDE;
  let blob = null;
  for (let count = 0; count < 5 && (!blob || blob.size > MAX_BYTES); count += 1) {
    const scale = Math.min(1, side / Math.max(picture.width, picture.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(picture.width * scale));
    canvas.height = Math.max(1, Math.round(picture.height * scale));
    const pen = canvas.getContext('2d');
    pen.fillStyle = '#ffffff';
    pen.fillRect(0, 0, canvas.width, canvas.height);
    pen.drawImage(picture, 0, 0, canvas.width, canvas.height);
    blob = await new Promise((done) => canvas.toBlob(done, 'image/jpeg', 0.85));
    side = Math.round(side * 0.7);
  }
  const headers = { 'content-type': 'image/jpeg' };
  const answer = await fetch(path, { method, headers, body: blob });
  const text = await answer.text();
  return answer.ok ? [text, ''] : ['', JSON.parse(text).error || ''];
} catch {
  return ['', ''];
} finally {
  field.value = '';
}
