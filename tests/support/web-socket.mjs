// The little of a WebSocket server that a stand-in for a model needs.
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";

const MAGIC = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const TEXT = 1;
const CLOSE = 8;

/**
 * Calls `onConnect({ headers, send, close })`, which returns what to do with
 * messages. Without a reason `close` just hangs up.
 */
export async function startSocketServer(onConnect) {
  const server = createServer().listen(0, "127.0.0.1");
  server.on("upgrade", (request, socket) => {
    const accept = createHash("sha1").update(request.headers["sec-websocket-key"] + MAGIC).digest("base64");
    socket.write(
      `HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`,
    );
    const send = (message) => socket.writable && socket.write(frame(JSON.stringify(message)));
    const close = (reason) => socket.writable && socket.end(reason ? closing(reason) : undefined);
    const onMessage = onConnect({ headers: request.headers, send, close });
    let bytes = Buffer.alloc(0);
    socket.on("error", () => {});
    socket.on("data", (chunk) => {
      bytes = Buffer.concat([bytes, chunk]);
      for (let next; (next = unframe(bytes)); bytes = bytes.subarray(next.size)) {
        if (next.kind === CLOSE) return socket.end();
        if (next.kind === TEXT) onMessage(JSON.parse(next.content));
      }
    });
  });
  await once(server, "listening");
  return { url: `ws://127.0.0.1:${server.address().port}`, close: () => server.close() };
}

function frame(text) {
  const content = Buffer.from(text);
  const head = content.length < 126 ? [content.length] : [126, content.length >> 8, content.length & 255];
  return Buffer.concat([Buffer.from([0x80 | TEXT, ...head]), content]);
}

/** Says goodbye with a reason, like the real server when the quota is used up. */
function closing(reason) {
  const content = Buffer.concat([Buffer.from([1011 >> 8, 1011 & 255]), Buffer.from(reason)]);
  return Buffer.concat([Buffer.from([0x80 | CLOSE, content.length]), content]);
}

/** Reads one message, which clients always send masked and here never in parts. */
function unframe(bytes) {
  if (bytes.length < 2) return null;
  let size = bytes[1] & 127;
  let at = 2;
  if (size === 126) {
    if (bytes.length < 4) return null;
    size = bytes.readUInt16BE(2);
    at = 4;
  } else if (size === 127) {
    if (bytes.length < 10) return null;
    size = Number(bytes.readBigUInt64BE(2));
    at = 10;
  }
  const start = at + 4;
  if (bytes.length < start + size) return null;
  const mask = bytes.subarray(at, start);
  const content = Buffer.from(bytes.subarray(start, start + size)).map((byte, i) => byte ^ mask[i % 4]);
  return { kind: bytes[0] & 15, content: content.toString(), size: start + size };
}
