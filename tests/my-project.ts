import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MyProject } from "../target/types/my_project";
import { expect } from "chai";

describe("my-project", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MyProject as Program<MyProject>;
  const user = provider.wallet;

  it("Creates a task", async () => {
    const taskId = new anchor.BN(1);
    
    const [taskPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("task"),
        user.publicKey.toBuffer(),
        taskId.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    await program.methods
      .createTask("Buy groceries", "Milk, eggs, bread", taskId)
      .accounts({
        task: taskPda,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const task = await program.account.task.fetch(taskPda);
    
    expect(task.title).to.equal("Buy groceries");
    expect(task.description).to.equal("Milk, eggs, bread");
    expect(task.isComplete).to.be.false;
    expect(task.owner.toString()).to.equal(user.publicKey.toString());
  });

  it("Updates a task", async () => {
    const taskId = new anchor.BN(2);
    
    const [taskPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("task"),
        user.publicKey.toBuffer(),
        taskId.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    // Create task
    await program.methods
      .createTask("Read book", "Finish chapter 5", taskId)
      .accounts({
        task: taskPda,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    // Update task to complete
    await program.methods
      .updateTask(true)
      .accounts({
        task: taskPda,
        user: user.publicKey,
        owner: user.publicKey,
      })
      .rpc();

    const task = await program.account.task.fetch(taskPda);
    expect(task.isComplete).to.be.true;
  });

  it("Deletes a task", async () => {
    const taskId = new anchor.BN(3);
    
    const [taskPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("task"),
        user.publicKey.toBuffer(),
        taskId.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    // Create task
    await program.methods
      .createTask("Test task", "This will be deleted", taskId)
      .accounts({
        task: taskPda,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    // Delete task
    await program.methods
      .deleteTask()
      .accounts({
        task: taskPda,
        user: user.publicKey,
        owner: user.publicKey,
      })
      .rpc();

    // Verify task is deleted
    try {
      await program.account.task.fetch(taskPda);
      expect.fail("Task should have been deleted");
    } catch (error) {
      expect(error.message).to.include("Account does not exist");
    }
  });
});