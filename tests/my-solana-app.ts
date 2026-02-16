import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { expect } from "chai";
import { MySolanaApp } from "../target/types/my_solana_app";

describe("my-solana-app", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.mySolanaApp as Program<MySolanaApp>;
  
  // 派生计数器账户的PDA
  const [counterPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("counter")],
    program.programId
  );

  it("初始化计数器", async () => {
    // 调用initialize指令
    const tx = await program.methods
      .initialize()
      .accountsPartial({
        counter: counterPda,
        user: anchor.getProvider().publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("初始化交易签名:", tx);

    // 验证计数器账户是否正确初始化
    const counterAccount = await program.account.counter.fetch(counterPda);
    console.log("初始化后的计数器状态:", counterAccount.count.toString());
    
    // 断言计数器初始值为0
    expect(counterAccount.count.toString()).to.equal("0");
  });

  it("递增计数器", async () => {
    // 调用increment指令
    const tx = await program.methods
      .increment()
      .accountsPartial({
        counter: counterPda,
      })
      .rpc();

    console.log("递增交易签名:", tx);

    // 验证计数器是否增加到1
    const counterAccount = await program.account.counter.fetch(counterPda);
    console.log("递增后的计数器状态:", counterAccount.count.toString());
    
    // 断言计数器值为1
    expect(counterAccount.count.toString()).to.equal("1");
  });

  it("多次递增计数器", async () => {
    // 连续递增5次
    for (let i = 0; i < 5; i++) {
      await program.methods
        .increment()
        .accountsPartial({
          counter: counterPda,
        })
        .rpc();
    }

    // 验证最终计数器值
    const counterAccount = await program.account.counter.fetch(counterPda);
    console.log("多次递增后的计数器状态:", counterAccount.count.toString());
    
    // 断言计数器值为6 (之前已经是1，再加5次)
    expect(counterAccount.count.toString()).to.equal("6");
  });
});
