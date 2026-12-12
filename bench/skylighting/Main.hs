-- SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
-- SPDX-License-Identifier: MIT OR Apache-2.0

-- | Measures Skylighting's speed on a corpus, as bench/src/main.rs does for
-- rubricator, syntect and tree-sitter.
--
-- Usage: skylighting-bench LANGUAGE DIR EXTENSIONS [ROUNDS]
--
-- LANGUAGE is python, latex, c, go or javascript; EXTENSIONS are separated
-- by commas. All files under DIR with one of the extensions (and valid
-- UTF-8) are read into memory first, in the order of their paths; each round
-- tokenizes all of them, and the fastest round counts. Skylighting gets each
-- file whole and goes through all of its tokens (its syntax definitions are
-- KDE's). Prints a line: its name, MiB/s and the tokens, separated by tabs.
module Main (main) where

import Control.Exception (evaluate)
import Control.Monad (foldM, forM, replicateM)
import qualified Data.ByteString as B
import Data.List (sort)
import qualified Data.Text as T
import qualified Data.Text.Encoding as TE
import GHC.Clock (getMonotonicTime)
import Skylighting (TokenizerConfig (..), defaultSyntaxMap, lookupSyntax, tokenize)
import System.Directory (doesDirectoryExist, listDirectory)
import System.Environment (getArgs)
import System.Exit (exitWith, ExitCode (..))
import System.FilePath (takeExtension, (</>))
import System.IO (hPutStrLn, stderr)
import Numeric (showFFloat)

files :: [String] -> FilePath -> IO [T.Text]
files extensions dir = do
  names <- sort <$> listDirectory dir
  fmap concat . forM names $ \name -> do
    let path = dir </> name
    isDir <- doesDirectoryExist path
    if isDir
      then files extensions path
      else
        if drop 1 (takeExtension path) `elem` extensions
          then do
            bytes <- B.readFile path
            pure (either (const []) pure (TE.decodeUtf8' bytes))
          else pure []

splitOn :: Char -> String -> [String]
splitOn c s = case break (== c) s of
  (a, []) -> [a]
  (a, _ : rest) -> a : splitOn c rest

main :: IO ()
main = do
  args <- getArgs
  (language, dir, extensions, rounds) <- case args of
    [l, d, e] -> pure (l, d, e, 3)
    [l, d, e, r] -> pure (l, d, e, read r)
    _ -> hPutStrLn stderr "usage: skylighting-bench LANGUAGE DIR EXTENSIONS [ROUNDS]" >> exitWith (ExitFailure 2)
  syntax <- case lookupSyntax (T.pack language) defaultSyntaxMap of
    Just s -> pure s
    Nothing -> hPutStrLn stderr ("no Skylighting syntax for " ++ language) >> exitWith (ExitFailure 2)
  codes <- files (splitOn ',' extensions) dir
  let bytes = sum (map (B.length . TE.encodeUtf8) codes)
      mib = fromIntegral bytes / 1048576 :: Double
      config = TokenizerConfig {syntaxMap = defaultSyntaxMap, traceOutput = False}
      tokens code = either (const 0) (sum . map length) (tokenize config syntax code)
      -- Each round tokenizes every file again: nothing is shared between
      -- rounds (see -fno-full-laziness in the cabal file).
      run = do
        start <- getMonotonicTime
        n <- foldM (\acc code -> (acc +) <$> evaluate (tokens code)) 0 codes
        end <- getMonotonicTime
        pure (end - start, n)
  hPutStrLn stderr $
    language ++ ": " ++ show (length codes) ++ " files, " ++ show bytes ++ " bytes ("
      ++ showFFloat (Just 1) mib " MiB), best of " ++ show rounds ++ " rounds"
  results <- replicateM rounds run
  let (time, n) = minimum results
  putStrLn ("skylighting tokens\t" ++ showFFloat (Just 2) (mib / time) "\t" ++ show (n :: Int))
