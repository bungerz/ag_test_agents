// The sea, and a soft note for what happens. Off until asked for.
const NOTES = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21];

export class Sound {
  start() {
    if (this.a) { this.a.resume(); return; }
    const a = (this.a = new (window.AudioContext ?? window.webkitAudioContext)());
    this.out = a.createGain();
    this.out.gain.value = 0.55;
    this.out.connect(a.destination);
    const echo = a.createDelay(1), back = a.createGain();
    echo.delayTime.value = 0.38; back.gain.value = 0.36;
    echo.connect(back).connect(echo); echo.connect(this.out);
    this.echo = echo;
    const long = a.sampleRate * 4, noise = a.createBuffer(1, long, a.sampleRate), d = noise.getChannelData(0);
    for (let i = 0, last = 0; i < long; i++) { last = last * 0.985 + (Math.random() * 2 - 1) * 0.06; d[i] = last; }
    for (let i = 0; i < 4000; i++) d[i] = d[i] * (i / 4000) + d[long - 4000 + i] * (1 - i / 4000);
    const sea = a.createBufferSource(), low = a.createBiquadFilter(), swell = a.createGain(), slow = a.createOscillator(), much = a.createGain();
    sea.buffer = noise; sea.loop = true; sea.loopEnd = (long - 4000) / a.sampleRate;
    low.type = 'lowpass'; low.frequency.value = 620; swell.gain.value = 0.32; slow.frequency.value = 0.09; much.gain.value = 0.14;
    slow.connect(much).connect(swell.gain); sea.connect(low).connect(swell).connect(this.out);
    sea.start(); slow.start();
  }

  stop() { this.a?.suspend(); }

  note(k, loud = 0.1, long = 1.3) {
    const { a } = this;
    if (!a || a.state !== 'running' || (this.next ?? 0) > a.currentTime) return;
    this.next = a.currentTime + 0.07;
    const o = a.createOscillator(), g = a.createGain(), t = a.currentTime;
    o.type = 'triangle';
    o.frequency.value = 220 * 2 ** (NOTES[k % NOTES.length] / 12);
    g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(loud, t + 0.02); g.gain.exponentialRampToValueAtTime(0.0008, t + long);
    o.connect(g); g.connect(this.out); g.connect(this.echo);
    o.start(t); o.stop(t + long);
  }
}
