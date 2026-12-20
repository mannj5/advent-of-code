
import Data.List (transpose)


main = do
    contents <- (map words . lines) <$> getContents
    print $ partOne (transpose $ (map read) <$> init contents) (last contents)


partOne :: [[Int]] -> [String] -> Int
partOne [] [] = 0
partOne (x:xs) (op:ops) = case op of
    "*" -> (mult x) + partOne xs ops
    "+" -> (add x) + partOne xs ops

mult :: [Int] -> Int
mult xs = foldr (*) 1 xs

add :: [Int] -> Int
add xs = foldr (+) 0 xs
