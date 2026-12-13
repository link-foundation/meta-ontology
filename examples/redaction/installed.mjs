// Run in a consumer directory after installing the JavaScript release archive.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { loadKernel } from "meta-ontology-kernel";
import { loadCatalog, openCatalog } from "meta-ontology-kernel/catalog";
import { loadBundledNetworks } from "meta-ontology-kernel/networks";

const catalog = openCatalog(await loadCatalog());
for (const name of [
  "contact_point",
  "contact_channel",
  "mailbox",
  "email_address",
  "telephone_number",
  "authentication_credential",
  "authentication_identifier",
  "credential_purpose",
  "credential_provider",
  "bearer_token",
  "provider_token",
  "private_key",
  "authentication_private_key",
  "personal_information",
  "sensitive_personal_information",
  "data_occurrence",
  "processing_context",
  "sensitivity_level",
  "sensitivity_assessment",
  "redaction_policy",
  "redaction_action",
  "redaction_decision",
]) {
  const id = `meta-ontology:${name}`;
  const concept = catalog.find(id);
  assert.equal(concept?.name, name, `missing catalog ID ${id}`);
  assert.deepEqual(
    concept.governance.classifications,
    [],
    `type-wide classification for ${id}`,
  );
}

for (const [name, external, kind] of [
  ["contact_point", "schema.ContactPoint", "~"],
  ["mailbox", "foaf.mbox", "value_of"],
  ["email_address", "schema.email", "value_of"],
  ["telephone_number", "schema.telephone", "value_of"],
]) {
  assert(
    catalog
      .find(name)
      .mappings.some(
        (mapping) => mapping.external === external && mapping.kind === kind,
      ),
    `missing ${name} ${kind} ${external} mapping`,
  );
}

for (const [source, kind, target] of [
  ["contact_point", "has_channel", "contact_channel"],
  ["mailbox", "narrower", "contact_channel"],
  ["email_address", "narrower", "contact_channel"],
  ["email_address", "identifies", "mailbox"],
  ["telephone_number", "narrower", "contact_channel"],
  ["authentication_credential", "authenticates", "authentication_identifier"],
  ["authentication_credential", "has_purpose", "credential_purpose"],
  ["bearer_token", "narrower", "authentication_credential"],
  ["provider_token", "narrower", "authentication_credential"],
  ["provider_token", "issued_by", "credential_provider"],
  ["authentication_private_key", "narrower", "private_key"],
  ["authentication_private_key", "narrower", "authentication_credential"],
  ["sensitive_personal_information", "narrower", "personal_information"],
  ["data_occurrence", "denotes", "thing"],
  ["sensitivity_assessment", "applies_to", "data_occurrence"],
  ["sensitivity_assessment", "in_context", "processing_context"],
  ["sensitivity_assessment", "has_sensitivity", "sensitivity_level"],
  ["redaction_decision", "applies_to", "data_occurrence"],
  ["redaction_decision", "in_context", "processing_context"],
  ["redaction_decision", "under_policy", "redaction_policy"],
  ["redaction_decision", "has_action", "redaction_action"],
]) {
  const from = catalog.find(source).id;
  const to = catalog.find(target).id;
  assert(
    catalog.document.relationships.some(
      (edge) => edge.from === from && edge.to === to && edge.kind === kind,
    ),
    `missing ${from} ${kind} ${to} relationship`,
  );
}

const kernel = await loadKernel();
const index = new URL(
  import.meta.resolve("meta-ontology-kernel/networks.json"),
);
const networks = JSON.parse(readFileSync(index, "utf8"));
const ontology = networks.find(
  ({ name }) => name === "data.concepts.redaction",
);
assert(
  ontology,
  "missing the redaction ontology in the packaged network index",
);
const suite = new URL(
  import.meta.resolve("meta-ontology-kernel/examples/redaction.lino"),
);
const result = kernel.run({
  command: "conformance",
  name: "redaction",
  suite: readFileSync(suite, "utf8"),
  base: [...loadBundledNetworks(), ontology],
});
assert.equal(result.ok, true, JSON.stringify(result));
assert.equal(result.all_passed, true, result.summary);
assert.equal(result.cases.length, 3);
console.log(
  `Installed redaction catalog and composition passed\n${result.summary.trimEnd()}`,
);
