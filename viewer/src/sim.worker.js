// Runs the real world (crates/watch, compiled to WebAssembly) away from the picture.
// The picture asks for "everything up to moment N" and gets one list of numbers per moment.
let world = null, run = 0, tick = 0, until = 0, busy = false;

const grab = () => new Float32Array(world.memory.buffer, world.seen_at(), world.seen_len()).slice();

function send(moments, more) {
  postMessage({ run, moments, ...more }, moments.map((m) => m.buffer));
}

function go() {
  const began = performance.now(), moments = [];
  while (tick < until && performance.now() - began < 30) {
    world.moment();
    tick += 1;
    moments.push(grab());
  }
  if (moments.length) send(moments);
  busy = tick < until;
  if (busy) setTimeout(go, 0);
}

onmessage = async ({ data }) => {
  if (data.wasm) {
    const made = await WebAssembly.instantiate(data.wasm, {});
    world = made.instance.exports;
    postMessage({ ready: world.sizes() });
  } else if (data.settle) {
    const { seed, luck, who, ideal } = data.settle;
    run = data.run;
    tick = until = 0;
    world.settle(seed, luck, who, ideal ? 1 : 0);
    const first = grab();
    const grows = new Float32Array(world.memory.buffer, world.land_at(), 36).slice();
    send([first], { grows });
  } else if (data.until > until) {
    until = data.until;
    if (!busy) { busy = true; go(); }
  }
};
