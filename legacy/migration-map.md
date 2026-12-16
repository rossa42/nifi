# Core migration map

The Java sources trace a FlowFile from the input queue through session commit.
The Rust packages below show where each responsibility is planned to live.

## Execution walkthrough

1. **Define the flow.** [`FlowController`] coordinates the runtime.
   [`StandardProcessGroup`] groups components, and [`StandardConnection`]
   connects a source to a destination.
2. **Schedule the work.** [`StandardProcessScheduler`] schedules execution.
   In [`ConnectableTask`], `invoke()` checks whether the component should
   wait, has work to do, and has room to route output before calling `onTrigger`.
3. **Open a session.** [`Processor`] defines the execution contract.
   In [`AbstractProcessor`], `onTrigger` creates a session, delegates the work,
   and calls `commitAsync()`. If the delegated work throws, it calls
   `rollback(true)`.
4. **Follow the data.** [`FlowFile`] exposes attributes and size.
   [`FlowFileRecord`] adds the content reference. [`StandardFlowFileRecord`]
   shows how new versions of a record are built.
5. **Resolve the session.** Read `get`, `write`, `transfer`, `commit`, and
   `rollback` in [`StandardProcessSession`] alongside the [`ProcessSession`]
   contract. To see when queue space becomes available, follow `poll` and
   `acknowledge` in [`StandardFlowFileQueue`] and `isFull` in
   [`AbstractFlowFileQueue`].

## Proposed mapping to Rust

| Package | Java references | Design question |
| --- | --- | --- |
| [nifi-core](../crates/nifi-core/) | [`FlowFile`], [`ProcessSession`], [`Relationship`], [`ProcessContext`] | What information does each FlowFile version retain, and which operations belong to a session? |
| [nifi-runtime](../crates/nifi-runtime/) | [`ProcessScheduler`], [`FlowFileQueue`], [`StandardProcessorNode`], [`ConnectableTask`] | When can a task run, and when does an input become available again? |
| [nifi-processors](../crates/nifi-processors/) | [`Processor`], [`AbstractProcessor`], [`TestRunner`], [`MockProcessSession`] | What does a processor receive, and how can a test observe its outputs and errors? |
| [nifi-repositories](../crates/nifi-repositories/) | [`ContentClaim`], [`RepositoryRecord`], [`SchemaRepositoryRecordSerde`] | What is persisted, and what needs to be recovered after a restart? |
| [nifi-cli](../crates/nifi-cli/) | [`NiFi`] and the [reference configuration](nifi/nifi-framework-bundle/nifi-framework/nifi-resources/src/main/resources/conf/nifi.properties) | Which startup options will the first flow need? |

## Repositories

| Data | Contract | Reference implementation |
| --- | --- | --- |
| State and location of active FlowFiles | [`FlowFileRepository`] | [`WriteAheadFlowFileRepository`] |
| Content bytes | [`ContentRepository`] | [`FileSystemRepository`] |
| Provenance event history | [`ProvenanceRepository`] | [`WriteAheadProvenanceRepository`] |

Maven substitutes variables in the `nifi.properties` template when building
the distribution. The resource POM defines the defaults. [Resource POM](nifi/nifi-framework-bundle/nifi-framework/nifi-resources/pom.xml)

## Reference tests

These cases come from the upstream Java tests. Running them in a full Java
checkout and comparing their results with a future Rust implementation are
part of the migration work.

| Case | Upstream test | Expected behavior |
| --- | --- | --- |
| Attributes | [`TestStandardFlowFileRecord`] (`testAttributeCopiedOnModification`) | Adding or removing an attribute in a copy preserves the original record. |
| Queue back pressure | [`TestStandardFlowFileQueue`] (`testBackPressure`) | At a ten-item limit, polling a full queue keeps back pressure in effect until the polled item is acknowledged. |
| Commit failure | [`StandardProcessSessionIT`] (`testCommitFailureRequeuesFlowFiles`) | If the repository update fails, the session raises an error and requeues the FlowFile. The queue has no outstanding acknowledgments. |
| Incomplete session | [`TestMockProcessSession`] (`cannotCommitWithUnaccountedCreatedFlowFile`) | The mock rejects a commit if the session leaves a newly created FlowFile unaccounted for. |
| Recovery | [`TestPartitionedWriteAheadEventStore`] (`testMaxEventIdRestored`) | After writing 20 events, the maximum event ID is still 19 after closing and reopening the store. |

## Proposed first case

Use a queue with a ten-item threshold for the back pressure test.

| Action | Expected value of `isFull()` |
| --- | --- |
| Insert nine items | `false` |
| Insert the tenth item | `true` |
| Remove one item with `poll` | `true` |
| Acknowledge the polled item with `acknowledge` | `false` |

A polled item counts toward the limit until it is acknowledged.

[`FlowController`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/FlowController.java
[`StandardProcessGroup`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-components/src/main/java/org/apache/nifi/groups/StandardProcessGroup.java
[`StandardConnection`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-components/src/main/java/org/apache/nifi/connectable/StandardConnection.java
[`StandardProcessScheduler`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/scheduling/StandardProcessScheduler.java
[`ConnectableTask`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/tasks/ConnectableTask.java
[`Processor`]: nifi-api/src/main/java/org/apache/nifi/processor/Processor.java
[`AbstractProcessor`]: nifi-api/src/main/java/org/apache/nifi/processor/AbstractProcessor.java
[`FlowFile`]: nifi-api/src/main/java/org/apache/nifi/flowfile/FlowFile.java
[`FlowFileRecord`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/controller/repository/FlowFileRecord.java
[`StandardFlowFileRecord`]: nifi/nifi-framework-bundle/nifi-framework/nifi-repository-models/src/main/java/org/apache/nifi/controller/repository/StandardFlowFileRecord.java
[`StandardProcessSession`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-components/src/main/java/org/apache/nifi/controller/repository/StandardProcessSession.java
[`ProcessSession`]: nifi-api/src/main/java/org/apache/nifi/processor/ProcessSession.java
[`StandardFlowFileQueue`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/queue/StandardFlowFileQueue.java
[`AbstractFlowFileQueue`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/queue/AbstractFlowFileQueue.java
[`Relationship`]: nifi-api/src/main/java/org/apache/nifi/processor/Relationship.java
[`ProcessContext`]: nifi-api/src/main/java/org/apache/nifi/processor/ProcessContext.java
[`ProcessScheduler`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core-api/src/main/java/org/apache/nifi/controller/ProcessScheduler.java
[`FlowFileQueue`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/controller/queue/FlowFileQueue.java
[`StandardProcessorNode`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-components/src/main/java/org/apache/nifi/controller/StandardProcessorNode.java
[`TestRunner`]: nifi/nifi-mock/src/main/java/org/apache/nifi/util/TestRunner.java
[`MockProcessSession`]: nifi/nifi-mock/src/main/java/org/apache/nifi/util/MockProcessSession.java
[`ContentClaim`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/controller/repository/claim/ContentClaim.java
[`RepositoryRecord`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/controller/repository/RepositoryRecord.java
[`SchemaRepositoryRecordSerde`]: nifi/nifi-framework-bundle/nifi-framework/nifi-flowfile-repo-serialization/src/main/java/org/apache/nifi/controller/repository/SchemaRepositoryRecordSerde.java
[`NiFi`]: nifi/nifi-framework-bundle/nifi-framework/nifi-runtime/src/main/java/org/apache/nifi/NiFi.java
[`FlowFileRepository`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/controller/repository/FlowFileRepository.java
[`WriteAheadFlowFileRepository`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/repository/WriteAheadFlowFileRepository.java
[`ContentRepository`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/controller/repository/ContentRepository.java
[`FileSystemRepository`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/main/java/org/apache/nifi/controller/repository/FileSystemRepository.java
[`ProvenanceRepository`]: nifi/nifi-framework-api/src/main/java/org/apache/nifi/provenance/ProvenanceRepository.java
[`WriteAheadProvenanceRepository`]: nifi/nifi-framework-bundle/nifi-framework-extensions/nifi-provenance-repository-bundle/nifi-persistent-provenance-repository/src/main/java/org/apache/nifi/provenance/WriteAheadProvenanceRepository.java
[`TestStandardFlowFileRecord`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-components/src/test/java/org/apache/nifi/controller/repository/TestStandardFlowFileRecord.java
[`TestStandardFlowFileQueue`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/test/java/org/apache/nifi/controller/TestStandardFlowFileQueue.java
[`StandardProcessSessionIT`]: nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/src/test/java/org/apache/nifi/controller/repository/StandardProcessSessionIT.java
[`TestMockProcessSession`]: nifi/nifi-mock/src/test/java/org/apache/nifi/util/TestMockProcessSession.java
[`TestPartitionedWriteAheadEventStore`]: nifi/nifi-framework-bundle/nifi-framework-extensions/nifi-provenance-repository-bundle/nifi-persistent-provenance-repository/src/test/java/org/apache/nifi/provenance/store/TestPartitionedWriteAheadEventStore.java
