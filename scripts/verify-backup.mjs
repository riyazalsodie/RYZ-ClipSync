import crypto from "node:crypto";
import fs from "node:fs";

const [command, file, password] = process.argv.slice(2);

if (command === "decrypt") {
  const container = JSON.parse(fs.readFileSync(file, "utf8"));
  const key = crypto.scryptSync(password, Buffer.from(container.crypto.salt, "hex"), 32);
  const decipher = crypto.createDecipheriv(
    "aes-256-gcm",
    key,
    Buffer.from(container.crypto.iv, "hex"),
  );
  decipher.setAuthTag(Buffer.from(container.crypto.authTag, "hex"));
  let plaintext = decipher.update(container.payload, "hex", "utf8");
  plaintext += decipher.final("utf8");
  const payload = JSON.parse(plaintext);
  console.log(
    `NODE DECRYPT OK items=${payload.history.length} images=${Object.keys(payload.images || {}).length} first=${payload.history[0]?.text}`,
  );
} else if (command === "encrypt") {
  const payload = {
    appVersion: "1.1.0",
    exportedAt: Date.now(),
    settings: {
      skipSecrets: true,
      captureImages: true,
      mergeDuplicates: true,
      captureHtml: true,
      pasteIntoPrevious: true,
      monitorClipboard: true,
      retentionDays: 0,
    },
    history: [{ type: "text", text: "node says hello", timestamp: 1_700_000_000_001 }],
    images: {},
  };
  const salt = crypto.randomBytes(16);
  const iv = crypto.randomBytes(12);
  const key = crypto.scryptSync(password, salt, 32);
  const cipher = crypto.createCipheriv("aes-256-gcm", key, iv);
  let ciphertext = cipher.update(JSON.stringify(payload), "utf8", "hex");
  ciphertext += cipher.final("hex");
  const authTag = cipher.getAuthTag().toString("hex");

  const container = {
    format: "clipsync-backup",
    version: 1,
    encrypted: true,
    metadata: { itemCount: 1, imageCount: 0, createdAt: Date.now(), appVersion: "1.1.0" },
    crypto: {
      algorithm: "aes-256-gcm",
      kdf: "scrypt",
      salt: salt.toString("hex"),
      iv: iv.toString("hex"),
      authTag,
    },
    payload: ciphertext,
  };
  fs.writeFileSync(file, JSON.stringify(container, null, 2));
  console.log("NODE ENCRYPT OK");
} else {
  console.error("usage: verify-backup.mjs <encrypt|decrypt> <file> <password>");
  process.exit(1);
}
