import Data.Char
import Data.Set (Set)
import qualified Data.Set as Set

main = do
    input <- getLine
    buttons <- getFuncs (words input) []
    print $ sum $ pressButtons buttons $ length buttons
    print $ sum $ spamButtons buttons buttons 0 Set.empty

getFuncs [] bs = pure bs
getFuncs (x:xs) bs = getFuncs xs $ (detFunc x):bs

detFunc :: [Char] -> (Int -> Int)
detFunc ('[':a:']':[]) = append (digitToInt a)
detFunc ('[':'*':a:']':[]) = multiply (digitToInt a)
detFunc ('[':'/':a:']':[]) = divide (digitToInt a)
detFunc ('[':a:'-':'>':b:']':[]) = replace (digitToInt a) (digitToInt b)
detFunc "[oct]" = octal
detFunc "[bksp]" = bksp

-- operation functions
-- [A]
append n num = 10*num + n
-- [*A]
multiply n num = num*n
-- [/A]
divide n num = div num n
-- [A->B]
replace :: Int -> Int -> Int -> Int
replace a b num = read $ swap <$> (show num)
  where
    swap c = if c == intToDigit a then intToDigit b else c
-- [oct]
octal :: Int -> Int
octal = read . convert
-- converting helper function
convert 0 = "0"
convert n = convert (div n 8) ++ show (rem n 8)
-- [bksp]
bksp num = div num 10

pressButtons bs n = go (id:bs) (getTriples (n+1)) Set.empty
  where
    go bs [] set = set
    go bs ((i, j, k):xs) set =
      let f1 = bs !! i
          f2 = bs !! j
          f3 = bs !! k
      in go bs xs $ Set.insert ((f1 . f2 . f3) 0) set

getTriples n = go 0 0 0 (n-1) []
  where
    go i j k n ts =
      if k == n then
        if j == n then
          if i == n then (i, j, k):ts
          else go (i+1) 0 0 n ((i, j, k):ts)
        else go i (j+1) 0 n ((i, j, k):ts)
      else go i j (k+1) n ((i, j, k):ts)

tryButton :: (Int -> Int) -> Int -> Set Int -> Maybe (Set Int, Int)
tryButton button num set =
  let newnum = button num
  in if Set.member newnum set || (length $ show newnum) > 4
    then Nothing
    else Just (Set.insert newnum set, newnum)

spamButtons [] bss num set = set
spamButtons (b:bs) bss num set =
  let result = tryButton b num set
  in case result of
    Nothing -> spamButtons bs bss num set
    Just (newset, newnum) ->
      let deeper = spamButtons bss bss newnum newset
      in spamButtons bs bss num deeper
