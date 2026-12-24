import { setTimeout as sleep } from "node:timers/promises";

/** Runs named tests one after another and reports whether all of them passed. */
export async function runTests(tests, context) {
  let passed = true;
  for (const [name, test] of Object.entries(tests)) {
    try {
      const note = await test(context);
      console.log(`ok   ${name}${note ? ` (${note})` : ""}`);
    } catch (error) {
      passed = false;
      console.log(`FAIL ${name}: ${error.message}`);
    }
  }
  return passed;
}

/** Polls until the check returns something truthy, and returns that. */
export async function until(check, what, attempts = 40) {
  for (let attempt = 0; attempt < attempts; attempt++) {
    const value = await check();
    if (value) return value;
    await sleep(100);
  }
  throw new Error(`Timed out waiting for ${what}`);
}
