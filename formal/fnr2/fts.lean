example : AIpp.FTS.check 1 0 0 (AIpp.FTS.canonical 1 0 0) = true := AIpp.FTS.complete 1 0 0
example : AIpp.FTS.check 1 0 0 [] = false := rfl
example : (AIpp.FTS.canonical 2 0 0).length = 2 := AIpp.FTS.canonicalLength 2 0 0
