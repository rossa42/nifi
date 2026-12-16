# Migration plan

The Java reference is Apache NiFi 2.13.0 with NiFi API 2.16.0. Choose a small
flow and identify the behavior to preserve. [Legacy sources](../legacy/README.md) · [Migration map](../legacy/migration-map.md)

## Initial decisions

| Question | What to record |
| --- | --- |
| Which extensions does the flow require? | Name and version of each extension added to the NiFi 2.13.0 baseline. |
| What needs to be compatible? | Flow behavior, flow definition imports, the management API, or extension execution. Evaluate each goal separately. |
| What should happen on failure? | Expected effects of a retry, session rollback, or restart. |
| What is the scope of the first release? | Processors, interfaces, persistence, and cluster deployment to consider. |

## Proposed sequence

1. **Choose a reference case.** Describe a flow with synthetic data, a
   success path, and a failure path. Fill in the template below.
2. **Document Java behavior.** Save the configuration and observable results
   for both paths so they can be compared again.
3. **Define the Rust contracts.** Identify the information the runtime,
   processors, and storage need to share for that case.
4. **Implement and compare.** Run the same case in both environments
   and record the differences before expanding the scope.

## Flow compatibility template

Copy this section for each flow under study.

| Field | What to record |
| --- | --- |
| Name and purpose | The outcome the flow should produce. |
| Java reference | NiFi 2.13.0 and API 2.16.0. Record processors, extension versions, properties, and connections. |
| Reproducible input | Content bytes, initial attributes, and prior state. |
| Expected output | Output relationship, FlowFile count, content, and attributes. |
| Reproducible failure | Failure condition, route taken, and final queue state. |
| Comparison | Fields that must match and rules for variable values such as timestamps or identifiers. |
| Evidence | Location of samples and results for each run. |
| Result | Pending, equivalent for this case, or differences documented. |

Apache NiFi's overview defines FlowFiles, processors, connections, and
repositories. [Apache NiFi overview](https://nifi.apache.org/nifi-docs/overview.html)
