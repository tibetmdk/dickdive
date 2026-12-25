// Stands in for the judge, which answers questions with probabilities.
import { createServer } from "node:http";
import { once } from "node:events";
import { setTimeout as sleep } from "node:timers/promises";

/**
 * `says` maps the name of a question to a probability, or to a function of what
 * the judge is told. Set `status` to make it fail and `delay` to make it slow.
 */
export async function startFakeJudge() {
  const usual = { for_us: 1, repeats: 0, finished: 0.5, stuck: 0, harm: 0 };
  const judge = { seen: [], says: {}, status: 200, delay: 0 };
  const server = createServer(async (request, response) => {
    if (request.method === "GET") return response.end("{}");
    const { state, questions } = JSON.parse(Buffer.concat(await request.toArray()).toString());
    judge.seen.push({ state, key: request.headers.authorization, questions: Object.keys(questions) });
    await sleep(judge.delay);
    if (judge.status !== 200) return response.writeHead(judge.status).end("{}");
    const answers = Object.keys(questions).map((name) => {
      const says = judge.says[name] ?? usual[name];
      return [name, { type: "noul", noul: typeof says === "function" ? says(state) : says }];
    });
    response.setHeader("content-type", "application/json");
    response.end(JSON.stringify({ answers: Object.fromEntries(answers) }));
  }).listen(0, "127.0.0.1");
  await once(server, "listening");
  judge.url = `http://127.0.0.1:${server.address().port}`;
  return judge;
}
