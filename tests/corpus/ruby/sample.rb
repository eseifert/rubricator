#!/usr/bin/env ruby
# frozen_string_literal: true
# A sample that tries the corners of Ruby.
require 'set'

module Shapes
  # A point.
  class Point < Struct.new(:x, :y)
    include Comparable
    attr_reader :name
    CONSTANT = 0x1F + 0b101 + 0o17 + 1_000 + 1.5e-3 + 3r + 2i

    def initialize(x = 0, y: 1, **opts, &block)
      @x, @y = x, y
      @@count ||= 0
      $global = :symbol
      super()
    end

    def <=>(other) = x <=> other.x

    def to_s
      "(#{x}, #{y}) \t é #{@name.inspect}"
    end
  end
end

text = <<~HEREDOC
  Indented #{1 + 2} here
  doc
HEREDOC
raw = <<-'RAW'
  no #{interpolation}
  RAW
two = [<<A, <<B]
first
A
second
B
regex = /a+b\/c/ix =~ "aab"
percent = %w[a b c] + %i(d e) + %q{single {nested}} + %Q<double #{x}>
re = %r{^/path/(\d+)$}m
cmd = `ls -la`
hash = { key: 'value', "str" => 1, :sym => nil, if: true }
[1, 2, 3].each_with_index.map { |v, i| v * i }.select(&:even?)
puts hash.fetch(:key) rescue nil
case x
when Integer then :int
when /re/ then :re
else :other
end
lambda = ->(a) { a.to_s }
p __FILE__, __LINE__, defined?(foo), self.class
=begin
block comment
=end
__END__
data after end
