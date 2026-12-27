import { open, test } from "nsh/test";

async function start() {
  try {
    return await open("../App.tsx", { width: 360, height: 480, clock: {} });
  } catch (error) {
    if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    return await open("../App.tsx", { clock: {} });
  }
}

test("draws the frames the pixel check reads", async () => {
  const app = await start();
  await app.waitFor("id:marker");
  await app.screenshot("frame-start.png");
  await app.clock!.runFor(450);
  await app.screenshot("frame-mid.png");
  await app.clock!.runFor(4000);
  await app.screenshot("frame-end.png");
});
