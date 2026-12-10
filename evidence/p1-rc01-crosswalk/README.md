# P1 RC-01 review crosswalk

RC-01 records the owner's allocation of the Decimal primitive to R1 and extended std.decimal to R8. The current gate aggregates four NUM-001 criterion states into each FR-032 row. RC-01 additionally requires an approved scope statement and a complete blocker evidence policy. The current policy sets complete to false. Per-criterion evidence and the scope and blocker statements each have their own review target.

| Criterion | Empty groups in the bound policy | Candidate evidence and review question |
| --- | --- | --- |
| FR-032-A | Negative, boundary | The numeric sum agrees with 3.50. CLI output is 3.5. Review numeric value as the criterion oracle and decide whether mixed-type refusal and a rounding edge belong to this addition row. |
| FR-032-B | Positive, boundary | Use successful finite division as the positive control. Review whether the divisor boundary should compare zero with the least positive subnormal. The existing negative group already checks a zero divisor. |
| NUM-001-01 | Negative, boundary | The rounding matrix supplies tie cases for subtraction, multiplication and division. Existing addition ties supply further candidate evidence. Decide which distinct rejection belongs to this rounding criterion versus NUM-001-03/04. |
| NUM-001-02 | Negative, boundary | The constructor probe rejects 1e6145d. The rounding matrix and public API probe exercise the normal threshold, least subnormal and largest finite value. Review applicability to each execution path and whether the constructor rejection needs a separate source fixture. |
| NUM-001-03 | Positive | The rounding matrix supplies finite subnormal and below-overflow outcomes with matching reference values. Review the positive oracle alongside the already bound overflow boundary and zero-division rejection. |
| NUM-001-04 | Positive, boundary | Public constructor inspection and mixed-product replay supply exact Int endpoint cases and non-finite input rejection. Review fixture IDs and decide which constructor checks need registered runtime evidence. |

The existing rounding and mixed-type replays are candidate observations on the pinned executable. The public constructor probe supplies implementation evidence separately. Each review should establish group applicability before changing bindings. A new gate input set requires its own evaluation and approved evidence identity.

[Rounding matrix](../p1-decimal-rounding-matrix/README.md) · [Type boundary](../p1-decimal-type-boundary/README.md) · [Finite representation](../p1-decimal-representation/README.md) · [Earlier addition ties](../p1-api-scope-controls/observations.json)
