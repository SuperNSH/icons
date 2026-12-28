import { open, test } from "nsh/test";

async function start() {
  try {
    return await open("../App.tsx", { width: 360, height: 480, clock: {} });
  } catch (error) {
    if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    return await open("../App.tsx", { clock: {} });
  }
}

async function timed<T>(what: string, step: Promise<T>): Promise<T> {
  const began = Date.now();
  const result = await step;
  console.log(`${what}: ${Date.now() - began} ms`);
  return result;
}

test("draws the frames the pixel check reads", async () => {
  const app = await timed("open", start());
  await timed("marker", app.waitFor("id:marker"));
  await timed("start picture", app.screenshot("frame-start.png"));
  await timed("to 450 ms", app.clock!.fastForward(450));
  await timed("mid picture", app.screenshot("frame-mid.png"));
  await timed("to the end", app.clock!.fastForward(4000));
  await timed("end picture", app.screenshot("frame-end.png"));
});
