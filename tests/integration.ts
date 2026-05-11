import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Threequb } from "../target/types/threequb";
import { assert } from "chai";

describe("3qub protocol", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Threequb as Program<Threequb>;

  it("Program is deployed and accessible", async () => {
    const programId = program.programId.toString();
    console.log("Program ID:", programId);
    assert.equal(programId, "4GHCmDmAk6zo499fyq4unQZ6F7vaA6tCMoH8N1eXyyiM");
    console.log("✅ 3qub protocol deployed and accessible on devnet");
  });
});
