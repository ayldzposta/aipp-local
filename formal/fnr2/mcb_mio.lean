example : AIpp.MCBMIO.check AIpp.MCBMIO.expected = true := AIpp.MCBMIO.complete
example : AIpp.MCBMIO.check [] = false := by decide
example : AIpp.MCBMIO.expected.length = 18 := AIpp.MCBMIO.lengthSound _ AIpp.MCBMIO.complete
