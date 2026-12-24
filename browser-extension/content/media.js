// Plays and pauses whatever the page is playing, on any site.
(() => {
  function players() {
    return [...document.querySelectorAll("video, audio")].filter((player) => player.currentSrc || player.srcObject);
  }

  /** The one being played, or else the one that takes up the most space. */
  function mainPlayer() {
    const size = ({ clientWidth, clientHeight }) => clientWidth * clientHeight;
    const all = players().sort((a, b) => size(b) - size(a));
    return all.find((player) => !player.paused && !player.ended) ?? all[0];
  }

  const commands = {
    pause: (player) => player.pause(),
    play: (player) => player.play(),
    mute: (player) => void (player.muted = true),
    unmute: (player) => void (player.muted = false),
  };

  async function media({ command }) {
    const player = mainPlayer();
    if (!player) return { found: false };
    await commands[command](player);
    return { found: true };
  }

  Object.assign(globalThis.dickdive, { media });
})();
