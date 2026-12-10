example : AIpp.MCBECFR.Step ⟨[1],[],[1]⟩ (.dispatch 1) ⟨[],[1],[1]⟩ := AIpp.MCBECFR.Step.dispatch
example : AIpp.MCBECFR.Step ⟨[],[1],[1]⟩ (.complete 1) ⟨[],[],[1]⟩ := AIpp.MCBECFR.Step.complete
example : AIpp.MCBECFR.Step ⟨[],[],[]⟩ (.register 1) ⟨[1],[],[1]⟩ := AIpp.MCBECFR.Step.register (by decide)
