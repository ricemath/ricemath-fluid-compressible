% Made by r/tools/generate.py. Do not edit.
\name{rayleigh_velocity_ratio}
\alias{rayleigh_velocity_ratio}
\alias{rayleigh_velocity_ratio_f32}
\title{rayleigh velocity ratio}
\description{Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.}
\usage{
rayleigh_velocity_ratio(gamma, mach)
rayleigh_velocity_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 0.}
}
\value{The ratio u/u*, the speed over the speed at Mach 1 (no unit).}
