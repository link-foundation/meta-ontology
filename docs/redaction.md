# Contact, credential, and redaction concepts

The version 1 catalog exports stable IDs in the form `meta-ontology:<name>`.
Use them to classify a parser capture after the application has interpreted
the value. A JSON capture and a prose capture are separate `data_occurrence`
instances and can both `denote` the same normalized `email_address`.
The parser supplies that association and retains each capture's source.

## Contact points and vocabulary mappings

A `contact_point` groups channels for reaching a person or organization
for a purpose. An `email_address` identifies a `mailbox`. A contact point can
link to a mailbox, an email address, or a `telephone_number` through
`has_channel`. A telephone number is a dialable contact channel.

| Local concept | External term | Catalog kind | How to read the mapping |
| --- | --- | --- | --- |
| `contact_point` | [`schema.ContactPoint`](https://schema.org/ContactPoint) | `~` | Both describe a point of contact for a person or organization. |
| `email_address` | [`schema.email`](https://schema.org/email) | `value_of` | The property supplies address text. The consumer can interpret it as an email address. |
| `mailbox` | [`foaf.mbox`](https://xmlns.com/foaf/spec/#term_mbox) | `value_of` | The property relates an owner to a personal mailbox. Its object, typically a `mailto:` URI, identifies the mailbox. |
| `telephone_number` | [`schema.telephone`](https://schema.org/telephone) | `value_of` | The property supplies telephone number text. The consumer interprets it using the available dialing context. |

`value_of` points from a local concept to an external property whose object
can identify or represent an instance of the concept. Consumers apply the
property's own vocabulary rules. For example, FOAF's primary-owner semantics
apply to a `foaf.mbox` assertion. An ordinary local email address can identify
a shared mailbox and carries no primary-owner assertion by itself.

## Credential purpose and identity

`provider_token` and `bearer_token` both specialize
`authentication_credential`. A provider token records who issued it, and an
application can classify it as a bearer token when presenting it suffices to
exercise the associated access. Some providers issue tokens bound to a separate
proof of possession. An `authentication_private_key` is a private key used
as an authentication credential by proving control of the key. Private keys used
for other purposes can be classified as `private_key`. [RFC 6750 §1.2](https://www.rfc-editor.org/rfc/rfc6750.html#section-1.2)

Use `authenticates` to link a credential to an `authentication_identifier`
when the account, service, or registered key it authenticates is known. Use
`has_purpose` for the use for which the credential was issued and `issued_by`
for a known `credential_provider`. These describe domain associations.
Applications supply evidence for each instance link, including any binding
between a bearer token and an identifier.

## Contextual sensitivity and policy

Use `sensitivity_assessment` to associate an occurrence and a processing
context with a `sensitivity_level`. Use `redaction_decision` to record the
action selected under a policy for that occurrence and context. Levels and
actions such as public, secret, retain, or hide are application data.
`sensitive_personal_information` specializes `personal_information` and
describes personal information whose use or disclosure can cause harm in a
processing context.

| Relationship | Source → target |
| --- | --- |
| `has_channel` | Contact point → contact channel |
| `identifies` | Email address → mailbox |
| `authenticates` | Authentication credential → authentication identifier |
| `has_purpose` | Authentication credential → credential purpose |
| `issued_by` | Provider token → credential provider |
| `denotes` | Data occurrence → represented thing |
| `applies_to` | Sensitivity assessment or redaction decision → data occurrence |
| `in_context` | Sensitivity assessment or redaction decision → processing context |
| `has_sensitivity` | Sensitivity assessment → sensitivity level |
| `under_policy` | Redaction decision → redaction policy |
| `has_action` | Redaction decision → redaction action |

The catalog edges give consumers the concept-level vocabulary. The composition
fixture uses the same relationship names for instance facts. It shows a contact
occurrence retained in a public directory and hidden in a user-specific export,
plus a captured bearer token assessed as secret in that export.

## Try it with an installed archive

Run [the installed consumer example](../examples/redaction/installed.mjs) in
a directory where the JavaScript archive has been installed. It looks up IDs
in `catalog.json`, loads the catalog ontology from `networks.json`, and runs
[the composition fixture](../js/examples/redaction.lino) using the
installed WASM kernel. The package check runs this example in a clean install,
including on the archive used to prepare a release.

From a checkout, run the same composition fixture through the native CLI.

```sh
cargo run --locked -- kernel conformance js/examples/redaction.lino \
  -n networks -n data.concepts.redaction=data/concepts/redaction.lino
```
