// Turns the pictures of a film into video, in a page of its own in the browser
// that took them: Chrome carries a VP9 encoder, so a film needs no other program.
// The pointer is drawn here, on the picture, so the filmed page never had one.
window.film = (() => {
  const KEY_MS = 2000, chunks = [];
  let canvas, ctx, encoder, scale, lastKey = -Infinity, failed = null;
  const ARROW = new Path2D("M0 0v21l5.5-5 3.6 8.4 4-1.7-3.6-8.2H17z");
  function pointer(x, y, down, touch) {
    ctx.save();
    ctx.scale(scale, scale);
    ctx.translate(x, y);
    if (down || touch) {
      ctx.beginPath();
      ctx.arc(0, 0, touch ? 20 : 16, 0, 2 * Math.PI);
      ctx.fillStyle = down ? "#e0314f73" : "#1114";
      ctx.fill();
      ctx.lineWidth = 2;
      ctx.strokeStyle = down ? "#e0314f" : "#fffc";
      ctx.stroke();
    }
    if (!touch) {
      ctx.lineWidth = 2;
      ctx.strokeStyle = "#fff";
      ctx.stroke(ARROW);
      ctx.fillStyle = "#111";
      ctx.fill(ARROW);
    }
    ctx.restore();
  }
  // A key or a reload, which leaves no trace a person could see.
  function label(text) {
    ctx.save();
    ctx.scale(scale, scale);
    ctx.font = "600 17px system-ui, sans-serif";
    const w = ctx.measureText(text).width + 32, x = (canvas.width / scale - w) / 2, y = canvas.height / scale - 64;
    ctx.beginPath();
    ctx.roundRect(x, y, w, 38, 9);
    ctx.fillStyle = "#111d";
    ctx.fill();
    ctx.fillStyle = "#fff";
    ctx.textBaseline = "middle";
    ctx.fillText(text, x + 16, y + 20);
    ctx.restore();
  }
  const base64 = (bytes) => new Promise((ok) => { const r = new FileReader(); r.onload = () => ok(r.result.slice(r.result.indexOf(",") + 1)); r.readAsDataURL(new Blob([bytes])); });
  return {
    async open(width, height, by) {
      scale = by;
      canvas = new OffscreenCanvas(width, height);
      ctx = canvas.getContext("2d");
      encoder = new VideoEncoder({
        output(chunk) { const data = new Uint8Array(chunk.byteLength); chunk.copyTo(data); chunks.push({ ms: Math.round(chunk.timestamp / 1000), key: chunk.type === "key", data }); },
        error(e) { failed = e; },
      });
      encoder.configure({ codec: "vp09.00.50.08", width, height, bitrate: 4_000_000, framerate: 30 });
    },
    // One picture of the page, and each moment of the film that shows it:
    // [ms, x, y, down, said], `said` a key that was pressed, or null.
    async add(jpeg, moments, touch) {
      const picture = await createImageBitmap(await (await fetch(`data:image/jpeg;base64,${jpeg}`)).blob());
      for (const [ms, x, y, down, said] of moments) {
        ctx.drawImage(picture, 0, 0, canvas.width, canvas.height);
        pointer(x, y, down, touch);
        if (said) label(said);
        const frame = new VideoFrame(canvas, { timestamp: ms * 1000 });
        const keyFrame = ms - lastKey >= KEY_MS;
        if (keyFrame) lastKey = ms;
        encoder.encode(frame, { keyFrame });
        frame.close();
        while (encoder.encodeQueueSize > 4 && !failed) await new Promise((r) => setTimeout(r, 1));
        if (failed) throw failed;
      }
      picture.close();
    },
    async close() {
      await encoder.flush();
      if (failed) throw failed;
      return Promise.all(chunks.map(async (c) => ({ ms: c.ms, key: c.key, data: await base64(c.data) })));
    },
  };
})();
