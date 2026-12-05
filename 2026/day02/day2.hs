import Data.Map

rmap = fromList [('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]
omap = fromList [('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)]
ymap = fromList [('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)]
gmap = fromList [('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)]
bmap = fromList [('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)]
vmap = fromList [('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]

main = do
  input <- getLine
  print $ robotWalk input
  print $ maxRobotWalk input

-- part 1
robotWalk :: String -> Int
robotWalk xs = go ('r':xs) 0
 where
  go (x:y:[]) acc = acc + dist x y
  go (x:y:xs) acc = go (y:xs) (acc + dist x y)

dist :: Char -> Char -> Int
dist 'r' c = rmap ! c
dist 'o' c = omap ! c
dist 'y' c = ymap ! c
dist 'g' c = gmap ! c
dist 'b' c = bmap ! c 
dist 'v' c = vmap ! c

-- part 2
maxRobotWalk xs = go xs 0 0 0 0 0 0
 where
  go [] rs os ys gs bs vs
   = 25 + rs*6 + ((os-1)*6) + ((ys-1)*6) + ((gs-1)*6) + ((bs-1)*6) + ((vs-1)*6)
  go (x:xs) rs os ys gs bs vs = case x of
    'r' -> go xs (rs+1) os ys gs bs vs
    'o' -> go xs rs (os+1) ys gs bs vs
    'y' -> go xs rs os (ys+1) gs bs vs
    'g' -> go xs rs os ys (gs+1) bs vs
    'b' -> go xs rs os ys gs (bs+1) vs
    'v' -> go xs rs os ys gs bs (vs+1)
