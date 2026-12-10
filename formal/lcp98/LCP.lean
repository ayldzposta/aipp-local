namespace AIpp.LCP98
theorem prepend (a : MLR.Step s t) (b : MLR.Run t u) : MLR.Run s u := MLR.Run.cons a b
theorem two (a : MLR.Step s t) (b : MLR.Step t u) : MLR.Run s u := MLR.Run.cons a (MLR.Run.cons b MLR.Run.nil)
end AIpp.LCP98
#print axioms AIpp.LCP98.prepend
#print axioms AIpp.LCP98.two
